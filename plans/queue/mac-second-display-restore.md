# Restore macOS window on its secondary display

## Goal and acceptance criteria

On macOS, Farhelm currently remembers only the primary display and treats window positions as untrusted whenever the
window sits on a secondary display. After quitting and reopening, or after Restart to update, a window kept on an
external monitor always reopens on the primary display—and if its size combined with the last primary-display origin no
longer fits there (or if a window on any display sat slightly past a screen edge), its size is discarded too and the
window shrinks to the capped default size.

Fix this so the macOS desktop app remembers which display the window was on, reopens it on that display whenever that
display is still connected, and preserves a usable saved window size when only the display or position is unusable.

Acceptance criteria:

1. **Stable display identity persisted cleanly.** `desktop-window.json` keeps `WINDOW_STATE_VERSION = 3` and adds an
   optional `display: Option<String>` field (`#[serde(default, skip_serializing_if = "Option::is_none")]`) holding the
   display's canonical UUID string from `PlatformDisplay::uuid()` on macOS (omitted on Wayland and until a display with
   a UUID has been remembered). Existing version 3 records without `display` continue to parse and restore on the
   primary display without resetting any user's window; older version 3 builds safely ignore the unknown JSON field;
   version 2 records, oversized files, and corrupt JSON remain rejected as unusable (`R-YG515`, `R-R7VWC`).
2. **All connected macOS displays observed and targeted.** On macOS, `desktop::facts` enumerates all connected displays
   with the primary display first (chaining the primary display with every other display whose `DisplayId` differs),
   reporting each display's full logical bounds and stable UUID (`display.uuid().ok().map(|u| u.to_string())`). On
   macOS, positions count as trusted before the window opens (so startup restoration can target the saved display); once
   the window is open, its position is trusted if and only if its current display has a UUID, and `Observed.display`
   carries that UUID when trusted. `desktop::Follower` subscribes to `cx.observe_window_display` in addition to
   `cx.observe_window_bounds`, because GPUI's `Window::bounds_changed` does not refresh the cached display read by
   `window.display(cx)` until the later `display_changed` task runs; keeping the display subscription prevents a bounds
   report made while crossing displays (before settle or on an immediate quit) from pairing the new display's
   coordinates with the old display's UUID.
3. **Window opens on the chosen display.** `desktop::restore_frame` maps the host's chosen display UUID back to the
   matching connected `gpui::DisplayId` and returns `(Option<(WindowBounds, Option<DisplayId>)>, FrameFollow)` using
   GPUI's own types (so `bootstrap.rs` continues reading no field of the desktop module's types).
   `bootstrap::window_options_at` sets `WindowOptions::display_id` alongside `WindowOptions::window_bounds` unless an
   agent run's `--window-size` override is active (in which case the agent size wins over both bounds and display,
   `R-HVJ4R`).
4. **Usable saved size preserved when only the display or position is unusable.** On platforms that report positions
   (macOS):
   - Narrow the monitor candidates to the single target monitor (the connected monitor matching `saved.display`, or the
     primary monitor `monitors[0]` when `saved.display` is absent or disconnected). Narrowing is required because GPUI
     on macOS reports every display at origin `(0, 0)`, so testing `usable_rect` against the full monitor list would
     wrongly accept a rectangle that only fits a different display.
   - When the saved display is connected (or the record carries no `display`, as in an upgraded version 3 record) and
     the complete saved rectangle fits that target display's full bounds (checked in 64-bit arithmetic without overflow,
     `R-CXWY8`), restore the exact saved rectangle on that display.
   - When the saved display is disconnected (falling back to the primary display) or the saved position no longer fits
     the target display (for example, a window slightly past a screen edge, or after a resolution or scaling change),
     keep the saved size centered on the target display whenever it is at least 320 by 240 and fits that target
     display's full bounds.
   - Fall back to the capped safe size (at most 1100 by 760, clamped to the display) centered on the target display only
     when the saved size itself does not fit.
5. **Existing window-state guarantees preserved.** Maximized windows reopen maximized on the display they were last
   ordinary or maximized on (when connected, else primary) with the restored, centered-size, or safe-fallback ordinary
   rectangle behind them (`R-PQG7D`, `R-81K6B`, `R-M9CM3`). A settled maximized report (when not fullscreen and its
   position is trusted) updates only the remembered display and keeps the ordinary rectangle unchanged; fullscreen
   reports and untrusted maximized reports change neither, and an untrusted ordinary report updates only the size
   (`R-63YFC`, `R-6M63Z`). On macOS, a display whose UUID cannot be queried is treated as untrusted position so its
   coordinates are never mixed with the prior display. Linux/Wayland behavior is unchanged (`R-4DY53`, `R-3P5K0`). All
   saved-frame and display decision rules remain in `FrameKeeper` (`R-YS429`).
6. **Specs, routing trigger, comments, and history updated.** Update `CONTRACT/desktop-chrome-and-ui.md` (`R-PQG7D`,
   `R-81K6B`), `crates/farhelm-desktop/INTERNALS.md` (`R-TFCB6`, `R-R7VWC`, `R-CXWY8`, `R-19MF7` including heading and
   `enforced_by`, `R-YS429`), `CONTRACT/index.md` (`window-frame-facts` trigger), `spec-lore/HISTORY.md`, and
   `spec-lore/crates/farhelm-desktop/HISTORY.md` in the PR whose code changes each behavior, and update every comment
   made false in touched Rust files (citing rule IDs instead of restating rules).
7. **Bookkeeping cleaned up.** Remove `review_feedback_queue/window-past-edge-loses-size.md` and its
   `review_feedback_queue/INDEX.md` line in PR 1 (where off-edge size preservation lands). Remove
   `efforts/user-experience-tweaks/mac-window-forgets-second-display.md`, remove its bullet from
   `efforts/user-experience-tweaks/INDEX.md` (updating the section count in `INDEX.md`'s top table of contents), and
   remove this plan's `TODO.md` entry in PR 2 (the last code PR).

## Decisions already made

- **Focused scope.** Keep the change scoped to secondary-display restoration and usable-size preservation on fallback;
  drop out-of-scope polish (such as persisting native fullscreen, shifting off-edge origins instead of centering, or
  changing Wayland placement) and follow the Product Council principles.
- **One remembered display only (accepted).** Store a single remembered display UUID with the frame. After a launch with
  an external display unplugged, the settled frame names the primary display, so replugging the external monitor later
  does not automatically send the window back. Do not add per-display frame memory.
- **Single macOS trust rule (no primary-without-UUID exception).** Before the window opens, macOS positions count as
  trusted (as today) so startup restoration can choose the saved display. Once the window is open, a window's position
  is trusted if and only if its current display has a UUID from `PlatformDisplay::uuid()`. Do not add a separate
  exception trusting a primary display whose UUID is unavailable.
- **No-workhorse mode (explicitly selected).** Execute at the session's own model and effort, forbidding
  `scode-galaxy-brain` and `scode-model-routing` (if `scode-galaxy-brain` is already active, this is the express
  instruction to stop it). Same-model sub-agents are allowed at the executor's judgment.
- **Per-PR review gate.** Option 1 (default): a single fresh-context reviewer on `opus` at `high` effort with the
  general charter below before finishing each PR.
- **No `vendor/` patches.** Vendored GPUI already provides `PlatformDisplay::uuid()`, `WindowOptions::display_id`,
  `MacWindow::open` targeting `display_id` for both windowed and `open_zoomed` launches,
  `Context::observe_window_display`, and `TestAppContext::simulate_display_added`. Do not edit anything under `vendor/`.
- **Compatible version 3 record format.** Keep `WINDOW_STATE_VERSION = 3` and add an optional `display: Option<String>`
  field rather than bumping to version 4. Existing version 3 records upgrade without losing anyone's primary-display
  frame, and older version 3 builds safely ignore the unknown JSON field. (Whether `FrameKeeper` holds the display ID in
  memory as `Option<String>` or `Option<uuid::Uuid>` converted at the JSON boundary—avoiding `Clone` churn on frame
  types—is a routine implementation choice; either keeps `desktop-window.json` identical.)
- **Save display UUID for primary displays too.** On macOS, save the current display's stable UUID whether it is
  currently primary or secondary, so swapping which display is primary in macOS Display Settings keeps Farhelm on the
  same physical display.
- **Effort brief left to plan review.** This is an ordinary code plan under `efforts/user-experience-tweaks.md`. Do NOT
  edit `efforts/user-experience-tweaks.md` (`Status:`, direction, existing decisions, `## Review of ...`, or adding new
  TODOs). Reassess the effort in the delivery report, explaining what was learned and recommending what to take on next.
- **Docs pages untouched.** Do NOT edit user-facing docs pages under `website/src/content/docs/` or
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Leave an optional factual
  pointer note in `website/docs-notes.d/` only if a non-obvious gotcha would otherwise be missed from the diff and
  `CONTRACT/`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled triage decisions:** Resolve
  `efforts/user-experience-tweaks/mac-window-forgets-second-display.md` — save a stable display identity with the window
  frame, reopen on that display on macOS when it is still connected, and keep a fitting saved window size centered when
  the display is disconnected or the saved position no longer fits instead of shrinking to the default size. Keep the
  change focused, clean, and unambiguous, under no-workhorse mode with an `opus` `high` per-PR review gate.
- **Binding repository constraints:**
  - `CONTRACT/desktop-chrome-and-ui.md` (`R-PQG7D`, `R-81K6B`, `R-4DY53`, `R-63YFC`, `R-A373P`) — window geometry
    restoration, macOS zoomed restore, Wayland size-only restore, no persisted fullscreen, minimum window size.
  - `crates/farhelm-desktop/INTERNALS.md` (`R-YS429`, `R-EFNDQ`, `R-TFCB6`, `R-YG515`, `R-K703W`, `R-R7VWC`, `R-CXWY8`,
    `R-BPZK4`, `R-19MF7`, `R-3P5K0`, `R-6M63Z`, `R-M9CM3`, `R-345Y1`, `R-RHD38`) — `FrameKeeper` owns all frame rules;
    private atomic writes; settle debouncing; version 2 rejection; full-bounds overflow-safe fit check; macOS display
    restoration.
  - `crates/gui/farhelm-gui/CONTRACT.md` (`R-ZD3T1`, `R-HVJ4R`) — bootstrap passes `FrameHost` uninterpreted and lets an
    agent run's `--window-size` override restored frame and display.
  - `crates/gui/farhelm-gui/INTERNALS.md` (`R-PHJV3`, `R-RQX27`) — continuous debounced saving; no `cfg(test)` branches
    in production code.
  - `crates/gui/INTERNALS.md` (`R-T2TN6`, `R-4K6V3`, `R-8MRC4`, `R-G645K`) — agent-verifiable GUI tests without a human;
    no detached tasks, threads/sleeps/clocks, or `unwrap`/`expect` in GUI callbacks.
  - `crates/gui/farhelm-gui/src/desktop/INTERNALS.md` (`R-DQP79`) — macOS 2-point zoom slack against the window's
    current display's `visible_bounds()`.
  - `CONTRACT/durability-and-upgrades.md` (`R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-CC2S1`),
    `CONTRACT/settings-and-preferences.md` (`R-6R5W6`, `R-FF3JB`), `crates/farhelm-helm/src/store/CONTRACT.md`
    (`R-YDKKK`), `INTERNALS.md` (`R-ZM4W8`, `R-F64VS`, `R-4DGJ9`), `CONTRACT/global.md` (`R-765KA`) — per-feature
    persisted-data compatibility without silent data loss, window state kept out of configuration export, and confirmed
    maximized-restore decision preserved.
  - `review_feedback_queue/AGENTS.md` ("Lifecycle") — remove `review_feedback_queue/window-past-edge-loses-size.md` and
    its `INDEX.md` entry in the PR that resolves off-edge size loss.
  - `vendor/README.md` — never edit upstream trees in `vendor/` without patch files (and none are needed here).
  - `AGENTS.md` ("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation").
- **Planner-proposed implementation choices (with rationale):**
  - **Split by behavior (no throwaway `id: None` plumbing):** PR 1 fixes unusable-position size preservation in
    `window_state.rs` alone (immediately user-visible, with its own changelog fragment and size-only spec updates); PR 2
    wires display identity end to end across `window_state.rs`, `lib.rs`, `desktop.rs`, and `bootstrap.rs` (editing PR
    1's changelog fragment and landing the display spec updates).
  - **Reuse existing `window_state.rs` fallback pipeline via candidate narrowing:** In PR 2, when `positions == true`,
    narrow the candidate monitor slice to the single target monitor (saved display if connected, else `monitors[0]`) and
    skip `usable_rect` when `saved.display` is `Some(_)` and disconnected; when `positions == false`, pass all monitors
    and skip `usable_rect`. Then `usable_rect`, `saved_size_fits_monitor` + `center_on_monitor`, and `safe_fallback` run
    unchanged without duplicating macOS vs Wayland fallback code.
  - **Group the ordinary frame and its display in `FrameKeeper`:** Keep the ordinary rectangle and its remembered
    display together in one value inside `FrameKeeper` so `placement`, first-launch immediate-maximize handling, and
    `remember_normal` cannot let them drift out of sync, while still letting a settled trusted maximized report update
    only the display field.
  - **Keep `bootstrap.rs` free of desktop-module field access:** Return `Option<(WindowBounds, Option<DisplayId>)>` from
    `desktop::restore_frame` (GPUI's own types) instead of a new `RestoredFrame` struct, preserving the documented
    bootstrap boundary (`bootstrap.rs` module docs and `docs/gpui/foundation-ownership.md`, "Bootstrap").
  - **Keep `Monitor` / `DisplayFrame` crate split and `mac: bool` test seam:** Introduce
    `Monitor { pub id: Option<String>, pub bounds: WindowRect }` in `farhelm-desktop` and
    `DisplayFrame { pub id: Option<String>, pub bounds: FrameRect }` in `farhelm-gui` (matching the existing
    `WindowRect` / `FrameRect` boundary, `R-YS429`). Extract pure `facts_from_displays` over plain values plus
    `restore_frame_with(..., mac: bool, ...)` (matching `menu::install`'s `mac: bool` convention, no `cfg(test)`
    branches, `R-RQX27`).

### Existing mechanisms to reuse or generalize

- **`crates/farhelm-desktop/src/window_state.rs`**: Reuse and generalize `WindowState`, `FrameKeeper`, `usable_rect`,
  `saved_size_fits_monitor`, `center_on_monitor`, `safe_fallback`, `current_normal`, `MaximizeState`, and
  `atomic_write_json`. No new persistence file, timer, or serializer.
- **`crates/gui/farhelm-gui/src/desktop.rs`**: Reuse and generalize `FrameFacts`, `Observed`, `Placement`,
  `restore_frame`, `facts`, and `Follower` (adding `cx.observe_window_display` beside `cx.observe_window_bounds`).
- **`crates/gui/farhelm-gui/src/bootstrap.rs`**: Reuse `window_options_at` and `open_main_window`, populating
  `WindowOptions::display_id` next to `WindowOptions::window_bounds` under the existing `agent_size.is_none()` guard.
- **`crates/farhelm-desktop/src/lib.rs`**: Reuse `frame_host` to bridge `farhelm_gui::desktop` types and
  `window_state::FrameKeeper`.
- **Vendored GPUI**: Reuse `PlatformDisplay::uuid()`, `WindowOptions::display_id`, `Context::observe_window_display`,
  and `TestAppContext::simulate_display_added` / `simulate_display_refresh_interval_change`.

### Suggested PR slicing (2 bite-sized PRs)

1. **PR 1 — `fix(desktop): keep fitting saved window size on fallback`**
   (`plan/mac-second-display-restore/01-keep-usable-size-on-fallback`):
   - In `crates/farhelm-desktop/src/window_state.rs`:
     - In `restore_rectangle`, when `positions == true` and `usable_rect` fails (for example, a window slightly past a
       screen edge, a monitor resolution shrink, or a frame from a disconnected display), fall through to the existing
       `saved_size_fits_monitor` + `center_on_monitor` path instead of jumping directly to `safe_fallback`. Use
       `safe_fallback` only when the saved size itself is not usable (`< 320x240` or exceeds the display's full bounds).
     - Keep `MaximizeState::Maximized` preserved on every valid record (with the centered saved size behind it when the
       size fits, or the safe fallback when the size does not fit) and unmaximized safe fallback on corrupt/v2 records.
     - Update comments in `window_state.rs` made false by this change, citing rule IDs instead of restating rules.
     - Update existing tests whose expectations or docstrings asserted the old capped fallback for a fitting size
       (`restore_frame_picks_default_saved_or_fallback_by_record`, `removed_monitor_uses_bounded_primary_fallback`, and
       `the_placement_restores_a_fitting_frame_and_falls_back_otherwise`), keeping a dedicated oversize case for the
       capped fallback and adding a slightly-past-screen-edge case and maximized-with-fitting-size-fallback case. If any
       test cited by `enforced_by` in `R-PQG7D` or `R-CXWY8` is renamed, update `enforced_by` in the same PR.
   - Update specs and history for the size-preservation behavior only (do NOT promise secondary-display restoration yet,
     since PR 2 delivers that):
     - `CONTRACT/desktop-chrome-and-ui.md`: update the size-fallback clauses of `R-PQG7D` (omitting the macOS display
       clause until PR 2) and update `R-81K6B`.
     - `crates/farhelm-desktop/INTERNALS.md`: update the size-fallback clauses of `R-CXWY8` and update `R-R7VWC`.
     - `spec-lore/HISTORY.md` ("Desktop app chrome"): add a dated entry for `R-PQG7D` and `R-81K6B` recording that a
       fitting saved size is kept and centered when the position is unusable, including behind a maximized window
       (superseding the 2026-12-24 entry's "safe size behind it" while keeping maximized reopen unchanged).
     - `spec-lore/crates/farhelm-desktop/HISTORY.md` ("The saved window frame"): add a dated entry for `R-CXWY8` and
       `R-R7VWC` recording that an unusable position no longer discards a fitting saved size.
   - Add a changelog fragment under `releasing/changelog.d/` (`kind: fixed`) describing that Farhelm now keeps a fitting
     saved window size centered instead of shrinking to the default size when the saved position no longer fits.
   - Remove `review_feedback_queue/window-past-edge-loses-size.md` and its line in `review_feedback_queue/INDEX.md`.

2. **PR 2 — `fix(gui): restore macOS window on its saved secondary display`**
   (`plan/mac-second-display-restore/02-macos-multi-display-restore`):
   - In `crates/farhelm-desktop/src/window_state.rs`:
     - Add `Monitor { pub id: Option<String>, pub bounds: WindowRect }` and optional `display: Option<String>` on
       `WindowState` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, keeping `WINDOW_STATE_VERSION = 3`),
       `Observed`, and the placement returned by `FrameKeeper::placement`. (Keep the ordinary rectangle and remembered
       display grouped together in one value in `FrameKeeper` so `placement`, first-launch handling, and
       `remember_normal` cannot let them drift.)
     - In `restore_frame` / `restore_rectangle`:
       - When `positions == true`: select the single target monitor (the connected monitor matching `saved.display` if
         present, else `monitors[0]`) and narrow candidates to `[target]`. Skip `usable_rect` when `saved.display` is
         `Some(_)` and did not match any connected monitor; otherwise run the existing `usable_rect` ->
         `saved_size_fits_monitor` + `center_on_monitor` -> `safe_fallback` pipeline on `[target]`. Return `target.id`
         with the frame and maximized flag.
       - When `positions == false` (Wayland): ignore saved `display` and position, pass all monitors as candidates to
         `saved_size_fits_monitor` + `center_on_monitor` -> `safe_fallback`, and return `display: None`.
     - In `FrameKeeper` (`remember_normal` / settle handling):
       - When an ordinary report (`!observed.maximized && !observed.fullscreen`) settles with `positions == true`,
         update both the ordinary rectangle and remembered display together; with `positions == false`, preserve prior
         origin and prior display.
       - When a maximized report (`observed.maximized && !observed.fullscreen`) settles with `positions == true`, update
         only the remembered display and keep the ordinary rectangle unchanged (so dragging a zoomed window to another
         display, or dragging a window to another display and zooming before settle, reopens maximized on the new
         display).
       - Fullscreen reports (`observed.fullscreen`) and untrusted reports (`positions == false` while maximized) change
         neither ordinary rectangle nor display.
     - Add unit tests covering v3 backward compatibility (missing `display`), `display` round-trip, connected secondary
       display restore (windowed and maximized), swapped primary/secondary order, disconnected display preserving
       fitting size vs capping oversize on primary, connected display whose resolution shrank, zoom keeping the ordinary
       rectangle while recording the display the window is maximized on (both drag-then-zoom-before-settle and moving a
       zoomed window between same-size displays), fullscreen changing neither frame nor display, untrusted display not
       corrupting prior display/origin, and unchanged Wayland behavior.
   - In `crates/gui/farhelm-gui/src/desktop.rs`:
     - Replace `FrameFacts.displays: Vec<FrameRect>` with `displays: Vec<DisplayFrame>`
       (`DisplayFrame { pub id: Option<String>, pub bounds: FrameRect }`), and add `pub display: Option<String>` to
       `Observed` and `Placement`.
     - Update `facts` via a pure `facts_from_displays` helper over plain values (displays, primary, window state,
       `mac: bool`) and `restore_frame_with(..., mac: bool, cx)` (matching `menu::install`'s `mac: bool` convention, no
       `cfg(test)` branches, `R-RQX27`) so on macOS (`mac == true`):
       - All connected displays are reported with the primary display first (chain the primary display with every other
         display whose `DisplayId` differs), each carrying `display.uuid().ok().map(|u| u.to_string())` and full bounds.
       - Before the window opens, macOS reports `positions_trusted = true`, as today, so the keeper can choose the saved
         display. Once the window is open, `window.display(cx)` supplies its current display, `positions_trusted` is
         true if and only if that display has a UUID, and `Observed.display` carries that UUID when trusted.
         `facts_from_displays` represents "no window yet" and "open window with no identifiable display" as distinct
         cases, and unit tests cover both.
       - On Linux (`mac == false`), displays remain sorted largest-first with `id: None` and
         `positions_trusted = false`.
     - In `restore_frame`, resolve `Placement.display` to the matching `DisplayId` from the connected-display snapshot
       and return `(Some((bounds_of(placement), display_id)), follow)` using GPUI's own types.
     - In `Follower`, store `_display: Option<Subscription>` from `cx.observe_window_display(window, ...)` alongside
       `_bounds`, documenting in the inline comment why it is needed (GPUI refreshes cached `display_id` in a later
       `display_changed` task after `bounds_changed`, so observing display changes prevents an early quit or pre-settle
       report from pairing new coordinates with the old display UUID).
   - In `crates/gui/farhelm-gui/src/bootstrap.rs`:
     - Update `window_options_at` and `open_main_window` to accept `Option<(WindowBounds, Option<DisplayId>)>` and set
       `options.display_id` alongside `options.window_bounds` when `agent_size.is_none()` (keeping `--window-size`
       precedence over both bounds and display, `R-HVJ4R`).
   - In `crates/farhelm-desktop/src/lib.rs`:
     - Wire `DisplayFrame.id`, `Observed.display`, and `Placement.display` in `frame_host` (and update its quit-flush
       test).
   - Update comments made false in `window_state.rs`, `desktop.rs`, and `bootstrap.rs`, citing rule IDs instead of
     restating rules.
   - Add/update tests in `crates/gui/farhelm-gui/src/desktop/tests.rs` and `crates/gui/farhelm-gui/src/bootstrap.rs`:
     - Use `cx.simulate_display_added(DisplayId::new(2), None)` to cover multi-display enumeration and
       UUID-to-`DisplayId` mapping in `restore_frame_with`, and `cx.simulate_display_refresh_interval_change` to
       exercise the `observe_window_display` subscription.
     - Note GPUI `TestPlatform` limits: `TestPlatform::open_window` always uses the primary display,
       `simulate_move_to_display` is `pub(crate)`, `TestDisplay::uuid` never fails, and test displays are 1920 by 1080.
       Cover a window on a secondary display, primary-first ordering when primary is not first or missing from
       `displays()`, trusted positions before the window opens on macOS, and untrusted positions for an open window
       whose display is missing or has no UUID via pure unit tests on `facts_from_displays`.
     - In `bootstrap.rs`, cover `WindowOptions::display_id` being set from restored placement and overridden (along with
       bounds) by agent `--window-size`.
   - Update specs, routing trigger, and history:
     - `CONTRACT/index.md`: add the `window-frame-facts` `[[trigger]]` on
       `paths = ["crates/gui/farhelm-gui/src/desktop.rs"]` opening `["crates/farhelm-desktop/INTERNALS.md"]` with
       `question = "Does this change which display, position trust, or window state the window side reports, or where it opens the window, which the desktop crate's frame keeper decides from?"`
       so changes to GUI frame facts route the desktop keeper rules.
     - `CONTRACT/desktop-chrome-and-ui.md`: add the macOS display clause to `R-PQG7D`.
     - `crates/farhelm-desktop/INTERNALS.md`: update `R-TFCB6`, `R-CXWY8` (target-display selection), `R-YS429` (window
       side also reports the display where identified), and `R-19MF7` (rename heading to "macOS remembers the window's
       display", update summary and detail including maximized display tracking and the no-UUID gap, and update
       `enforced_by` to name the new `desktop/tests.rs` and `window_state.rs` tests alongside `review`).
     - `spec-lore/HISTORY.md`: append the macOS display-restoration sentence to PR 1's entry for `R-PQG7D` and
       `R-81K6B`.
     - `spec-lore/crates/farhelm-desktop/HISTORY.md`: update PR 1's entry to cover `R-19MF7`, `R-TFCB6`, `R-CXWY8`, and
       `R-R7VWC` together.
     - Optional cleanup: remove the now-false "A window on another Mac display reopens on the primary one" bullet in
       `docs/gpui/parity/desktop-integration-and-linux-packaging.md`, "Deviations".
   - Edit PR 1's changelog fragment under `releasing/changelog.d/` to add that Farhelm on macOS now reopens on the
     display where it was last left when still connected.
   - Remove `efforts/user-experience-tweaks/mac-window-forgets-second-display.md`, remove its bullet from
     `efforts/user-experience-tweaks/INDEX.md` (and decrement the section count in its TOC), and remove this plan's
     `TODO.md` entry.

### Validation approach

Choose and report checks per `.agents/test-evidence.md` and `.agents/validation.md` (apply `.agents/test-authoring.md`
for all test changes and supply it verbatim to the reviewer; run the test-sleep check per `docs/test-sleep-check.md` on
touched Rust tests):

- Narrow Rust unit/GUI tests recorded via `python3 scripts/record-test-run.py`:
  - `farhelm-desktop` window-state and `desktop_on_quit` tests (`window_state::tests::*` and quit flush test).
  - `farhelm-gui` desktop and bootstrap tests (`desktop::tests::*`, `bootstrap::tests::*`).
- Linux end-to-end window-frame lifecycle check (`python3 -B scripts/gui-lifecycle.py`, recorded via
  `python3 scripts/record-test-run.py` per `.agents/validation.md`) when window frame saving or restoring changes.
- Structural checks: `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `dprint check` on touched Markdown/JSON files, and clippy/check on
  `farhelm-desktop` and `farhelm-gui` (keep platform-specific branches using `cfg!(target_os = ...)` rather than
  `#[cfg(target_os = ...)]` so every branch is type-checked on Linux too).
- Note for the delivery report: real multi-monitor macOS window placement via AppKit (`MacDisplay::uuid()` +
  `MacWindow::open`) is part of the acknowledged native-glue manual-test surface (`R-EFNDQ`) and is not exercised live
  on Linux; mention it honestly as a manual-check note if executed on Linux.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with the following charter verbatim, supplying the original request, settled decisions,
this outline, the current diff, and the proposed departure (what changed, why it is necessary, and which simpler
alternative was ruled out):

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

A new parser, installation registry, recovery protocol, compatibility layer, vendored GPUI patch, or a new mechanism
doing the job of an existing one can signal such a departure; these are examples, not a blacklist. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Reuse an existing review or checkpoint that can answer
this question rather than scheduling periodic swarms or reviewing every helper. Give any same-model sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task—if discovered mid-unit, leave that part
unimplemented and report the dependency back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by its GitHub repository `scode/farhelm`
(never by path). The checkout is the nearest Git worktree or jj workspace containing the session's working directory (a
`.git` file counts as well as a `.git` directory; never try an enclosing checkout if the nearest one fails).

Your first action is to confirm that at least one remote of that nearest checkout points at `scode/farhelm` (comparing
host, owner, and repository name regardless of SSH/HTTPS or `.git` suffix). If it does not, stop immediately before the
resume protocol, write nothing (do not create or touch any log file), and report that the goal must be started from a
checkout of `scode/farhelm`. Every repository file path in this goal is relative to that checkout's root.

## Resume protocol

Right after the checkout check, resolve the plan's working log by running
`cargo xtask records path plan/mac-second-display-restore` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"); `log.md` in that printed directory is the plan's working log (never create a log file
beside the checkout). Invoke the `agent-resumeable` skill with that `log.md` path:

- If `log.md` already exists, read it in full and resume where the previous session left off, cross-checking the log
  against reality (VCS state, open `plan/mac-second-display-restore/*` PRs on GitHub, and any `## Decisions` entries in
  this plan file) rather than starting over.
- If `log.md` does not exist, this is a fresh start.

## Execution mode

Run in **no-workhorse mode** (explicitly selected):

- Do not send any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, stop it now—this explicit no-workhorse selection is the user's instruction to do
  so.
- Sub-agents at your own model and effort are allowed and encouraged where they finish independent work sooner without
  costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict, while you retain
  ownership of the `jjstack` stack and every PR).
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked
  questions and reports, the step-11 whole-stack spec-compliance review, and the step-11 holistic user-facing text
  review on `gemini-4-neon` at `high` effort via Antigravity if user-visible text changed) are exempt from any
  delegation restriction, as is the per-PR `opus` `high` review gate demanded below. Launch any reviewer whose model is
  not available natively through `$scode-harness-shellout`.

## PR discipline

Build the work as a linear stack of draft PRs using the `jjstack` skill:

- Base the stack on `main@origin` (or on this plan's own open `plan/mac-second-display-restore/*` PRs when resuming,
  setup per `plans/.agents/executing.md`, "Executing one plan", step 6), never on another plan's PRs.
- Name bookmarks `plan/mac-second-display-restore/<nn>-<short-name>`.
- Keep every PR a draft; never mark a PR ready and never merge.
- Stay on the step-6 base for the entire run—never rebase onto `main@origin` mid-stack or before delivery (the landing
  monitor owns the single serialized careful rebase at landing).
- Restructure an owning PR rather than stacking a correction PR on top (including across this plan's own open PRs from
  an earlier run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for `releasing/changelog.d/`.

## Review gate

Before finishing each PR in the stack, run a single fresh-context code review on **`opus`** at **`high`** effort (an
explicit demand for that exact model and effort, launched as a native sub-agent or through `$scode-harness-shellout`; do
not copy shell commands into this goal). Supply the reviewer with the full charter below, the root of the checkout you
are running in, the commit range or bookmark to review, the full text of `.agents/test-authoring.md` when the PR adds or
edits tests, and a private findings file path in your scratch directory:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address valid findings in the owning PR before moving on to the next PR.

Do **not** run a spec-compliance review per PR. Once the whole stack is complete, run the single whole-stack
spec-compliance review in `plans/.agents/executing.md`, "Executing one plan", step 11. Because this plan changes window
frame restoration rather than user-visible in-app copy, the step-11 holistic user-facing text review (`gemini-4-neon` at
`high` effort via Antigravity per `.agents/user-facing-text-review.md`) is only needed if the net diff adds or modifies
any user-visible in-app wording; otherwise note in the delivery report that it was skipped because no user-visible text
changed.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to watch
memory and disk for the rest of the run, and act when either heads for exhaustion. Never write a custom watchdog.

- **Script, status file, and watched paths:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory
  with `realpath` at run time. Put the status file at `farhelm-plan-mac-second-display-restore-watchdog.json` in the
  parent directory of the executing checkout (derived per `scode-build-goal`'s "Placing the files" section; **never**
  inside the `plan/mac-second-display-restore` record directory). Pass `--path` for: the root of the checkout you are
  running in, the home directory, the system temporary directory, the directory holding the status file, your session's
  scratch directory, and any worktree or build directory created on another filesystem (restart the sampler with it
  added). Use the 60-second interval and default alert levels (filesystem under 5 GiB free—or under a quarter of its
  size for one smaller than 20 GiB—or under 10% free while under 20 GiB; memory, including any cgroup limit, under 10%
  available while under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the mechanism on throwaway status files in
  your scratch directory with `--interval 5` run the same way as the real ones: `--synthetic-alert` delivers `ALERT`,
  killing a sampler via the `pid` in its status file reports an exit, and `--stall-after 2` watched by an observer armed
  first produces `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep the two in step: when either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
  acknowledge it and arm a fresh observer; on `STALE`, stop the hung sampler via `wake-on-exit stop`, check its
  `stdout.log` for any unrecorded alert, arm a fresh sampler, and run `check`.
- **Acting on it:** On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, reclaim owned worktrees or
  build caches, wait for or kill the responsible delegate, and resume only once `check` passes (if nothing owned frees
  enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat
  age or unreadable source, pause launches until monitoring is restored and `check` passes (stop any hung sampler before
  restarting so two never write the same status file; if a restarted sampler dies before writing or stays unreadable,
  log a blocker until the next natural boundary). `RECOVERED` or `FRESH` needs only `check`. Run `watchdog check` before
  every new workload launch and at natural boundaries (delegate return, PR finished, handoff).
- **Fallback and lifecycle:** If the harness has neither notification mechanism or verification fails, log that, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the interval). Without `deno`, launches pause until it is available. Record handles,
  status/watched paths, and mechanism in the working log and handoff notes; on resume, stop any still-fresh earlier
  sampler before starting yours and run `check` before the first launch. Stop owned monitors when the plan closes.

## Decision logging and unattended fallback

Log consequential design choices in the working log as they happen with a scannable `DECISION` label and the
alternatives considered.

Follow `plans/AGENTS.md`, "Unattended means no questions" and `plans/.agents/executing.md`, "Executing one plan", step
10 (Blocking): never ask the maintainer anything in conversation—not even an optional question or an offer of follow-up
work. Decide routine implementation forks within the agreed scope and log them as `DECISION`. If a decision only the
maintainer can make arises (material scope expansion, weakened guarantee, omitted required behavior, or an unlisted spec
rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all
consistent work, write the cold-read Blocked question, and block via `queue block`. Put non-blocking observations and
potential follow-ups into the delivery report.

## Dependencies

None.

## Done criterion

The goal is achieved when:

- Every PR in the linear draft stack exists on GitHub and has passed its `opus` `high` review gate;
- All acceptance criteria hold, including updated specs, `CONTRACT/index.md` trigger, history entries, changelog
  fragment, removal of `review_feedback_queue/window-past-edge-loses-size.md` and its `INDEX.md` entry in PR 1, removal
  of `efforts/user-experience-tweaks/mac-window-forgets-second-display.md` and its `INDEX.md` entry in PR 2, and removal
  of this plan's `TODO.md` entry in PR 2; and
- Any latest `## Decisions` entry on this plan is satisfied.

Delivering the report is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of this goal.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `R-4DY53` (`CONTRACT/desktop-chrome-and-ui.md`) and `R-3P5K0` (`crates/farhelm-desktop/INTERNALS.md`): On Wayland,
  keep a usable saved size and maximized state, leave placement to the compositor, and never replace the remembered
  origin with a reported one.
- `R-63YFC` (`CONTRACT/desktop-chrome-and-ui.md`) and `R-6M63Z` (`crates/farhelm-desktop/INTERNALS.md`): Native
  fullscreen is never persisted and never overwrites the ordinary frame, its display, or the maximized flag; a window
  restored maximized is not followed until it reports itself maximized.
- `R-A373P` (`CONTRACT/desktop-chrome-and-ui.md`): Minimum window size stays 720 by 560 logical pixels.
- `R-EFNDQ` (`crates/farhelm-desktop/INTERNALS.md`) and `R-T2TN6` (`crates/gui/INTERNALS.md`): Everything except native
  OS window placement is covered by automated tests that need no human; report native placement honestly as the
  remaining manual-test surface.
- `R-YG515`, `R-K703W`, `R-BPZK4`, `R-M9CM3`, `R-345Y1`, `R-RHD38` (`crates/farhelm-desktop/INTERNALS.md`): Version 2
  records still take the unmaximized safe fallback once; state stays in bootstrap's resolved state directory; frames
  store origin + content size in logical pixels; macOS maximized restore positions hidden at the ordinary frame on the
  chosen display and zooms before showing; first-launch opening frame is kept behind an immediate zoom; writes remain
  debounced (1s settle or quit) and atomic with 0600 permissions; write failures warn only.
- `R-DQP79` (`crates/gui/farhelm-gui/src/desktop/INTERNALS.md`): macOS 2-point zoom slack continues to compare against
  the window's current display's `visible_bounds()`.
- `R-ZD3T1`, `R-HVJ4R` (`crates/gui/farhelm-gui/CONTRACT.md`): Bootstrap passes `FrameHost` uninterpreted, reads the
  saved frame before opening the window, and lets an agent run's `--window-size` win over both restored bounds and
  restored display.
- `R-PHJV3`, `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`): Continuous debounced saves (nothing waits for quit); no
  `cfg(test)` branches in production code.
- `R-4K6V3`, `R-8MRC4`, `R-G645K` (`crates/gui/INTERNALS.md`): No detached tasks, no threads, sleeps, or system clock
  reads, and no `unwrap` or `expect` in GUI callbacks.
- `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-CC2S1` (`CONTRACT/durability-and-upgrades.md`): Additive version 3 compatibility
  preserves existing persisted window state without data loss, and the window record (now with a display UUID) stays out
  of configuration export.
- `R-6R5W6`, `R-FF3JB` (`CONTRACT/settings-and-preferences.md`): The window frame is not a shared preference, so it
  stays in its local machine file.
- `R-YDKKK` (`crates/farhelm-helm/src/store/CONTRACT.md`): App-level files including `desktop-window.json` and its
  display UUID stay outside `helm.db` and never enter a configuration export.
- `R-ZM4W8`, `R-F64VS`, `R-4DGJ9` (`INTERNALS.md`): Keep version 3 records readable in both directions across builds;
  preserve the 2026-12-24 confirmed decision that a maximized window reopens maximized; reconcile every rule that
  restates the changed behavior together.
- `R-765KA` (`CONTRACT/global.md`): General product wording may leave the Wayland exception to `R-4DY53`.

### Must change

All changes below follow directly from the settled TODO entry and kept finding (none requires separate maintainer
confirmation under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"):

- **`R-PQG7D`** (`CONTRACT/desktop-chrome-and-ui.md`, size clauses in PR 1 and display clause in PR 2; update
  `enforced_by` in PR 1 if any cited test is renamed):
  - Current summary: "The desktop app restores its last ordinary window rectangle only when it fits a connected display,
    and otherwise uses a safe centered size. A window closed maximized reopens maximized either way, unless the saved
    record is unusable."
  - Planned final summary (after PR 2; PR 1 omits ", on macOS on the display the window was last on while that is
    connected"): "The desktop app restores its last ordinary window rectangle when it fits, on macOS on the display the
    window was last on while that is connected. When only the display or position is unusable it centers the saved size
    if that fits, and otherwise uses a safe centered size (Wayland: R-4DY53). A window closed maximized reopens
    maximized either way, unless the saved record is unusable."
  - Planned detail alignment (PR 1 omits the display parts of the first three sentences; PR 2 completes them; keep the
    existing "Why that is accepted on a smaller display: it does no harm, and one click changes it." line):
    > The app remembers its last ordinary window rectangle and whether it was maximized when it closed, and on macOS the
    > display it was on. On the next launch on macOS it opens on that display if it is connected, and otherwise on the
    > primary display (a display macOS cannot identify is R-19MF7's gap). It restores the exact rectangle when the
    > remembered display is connected, or the record names none, and the rectangle fits there. If the display is gone or
    > the position no longer fits, it keeps the saved size, centered, when that size fits the display it opens on.
    > Otherwise it uses a safe size centered on that display.
    >
    > A window that was maximized when it closed reopens maximized in every one of these cases, with that rectangle, the
    > centered saved size or the safe size behind it for when the user restores the window. If the app can't use the
    > saved record at all, the window opens at the safe size and not maximized.
- **`R-81K6B`** (`CONTRACT/desktop-chrome-and-ui.md`, PR 1):
  - Current summary: "On macOS a maximized window first appears zoomed, and Zoom returns it to the ordinary frame behind
    it: the remembered one, or the safe size when that no longer fits (R-PQG7D)."
  - Planned new summary: "On macOS a maximized window first appears zoomed, and Zoom returns it to the ordinary frame
    behind it: the remembered rectangle, the centered saved size when only the display or position was unusable, or the
    safe size when the size no longer fits (R-PQG7D)."
- **`R-R7VWC`** (`crates/farhelm-desktop/INTERNALS.md`, PR 1):
  - Current summary: "A missing window file keeps first-run defaults; corrupt, unsupported or display-unsafe state gets
    a monitor-fitting centered fallback."
  - Planned new summary: "A missing window file keeps first-run defaults; a corrupt or unsupported record gets the
    centered safe size, fitted to the display. A valid record whose display or frame is unusable follows R-CXWY8."
  - Planned detail alignment: "Beyond R-PQG7D (when a saved window comes back and what replaces it): a missing file is a
    first run, not evidence of a bad frame."
- **`R-CXWY8`** (`crates/farhelm-desktop/INTERNALS.md`, size-fallback clauses in PR 1, target-display clauses in PR 2;
  update `enforced_by` in PR 1 if any cited test is renamed):
  - Current summary: "Where window positions are reported, a saved frame is restored only if it fits entirely on one
    connected monitor's full bounds (not its work area), checked without arithmetic overflow; on Wayland R-3P5K0 keeps a
    usable saved size instead."
  - Planned final summary (after PR 2; PR 1 describes centering a usable saved size when the position does not fit, and
    PR 2 adds target-monitor selection by saved display): "Where window positions are reported, a saved frame is
    restored at its saved position only if it fits entirely on its target connected monitor's full bounds (not its work
    area), checked without arithmetic overflow; when only the position or saved display is unusable, a usable saved size
    is centered on the target monitor instead of shrinking to the capped fallback."
  - Planned final detail alignment:
    > Beyond R-PQG7D: where window positions are reported (not on Wayland, R-3P5K0), the complete saved frame must fit
    > the display it is restored on: the saved one if connected, otherwise the primary. The check uses that display's
    > full bounds, not its work area (GPUI's visible bounds). A saved size is usable if it is at least 320 by 240 and
    > fits those bounds. If the saved display is gone or the position does not fit, a usable size is centered there. The
    > capped fallback applies only when the size is not usable.
- **`R-TFCB6`** (`crates/farhelm-desktop/INTERNALS.md`, PR 2):
  - Current summary: "The window rectangle and maximized flag are stored in desktop-window.json, version 3, in GPUI's
    logical pixels, separately from client credentials."
  - Planned new summary: "The window rectangle, maximized flag and optional stable display UUID are stored in
    desktop-window.json, version 3, in GPUI's logical pixels, separately from client credentials."
  - Planned detail alignment: append: "The optional `display` field holds the UUID of the display the window was last
    on. It is absent on Wayland, and on macOS until a display with a UUID has been remembered. Moving to a display
    without one leaves the field as it was (R-19MF7). A record without the field is valid, and on macOS it means the
    primary display. On macOS the rectangle's origin is applied relative to the display the record names, or to the
    primary display when it names none."
- **`R-YS429`** (`crates/farhelm-desktop/INTERNALS.md`, PR 2 — preserves the invariant that all saved-frame and display
  decisions stay in `FrameKeeper`):
  - Current detail opening: "The window side reports the frame, whether the window is maximized ... and fullscreen".
  - Planned detail opening: "The window side reports the frame, the display it is on where the platform identifies one,
    whether the window is maximized (on macOS within the zoom slack of R-DQP79) and fullscreen, and says when the window
    has settled; which report becomes the saved frame and display is decided only in the keeper."
- **`R-19MF7`** (`crates/farhelm-desktop/INTERNALS.md`, PR 2 — update heading, summary, detail, and `enforced_by`):
  - Current heading: "macOS considers only the primary display"
  - Planned new heading: "macOS remembers the window's display"
  - Current summary: "On macOS only the primary display is considered, so a window last moved to another display reopens
    on the primary one (gap in detail)."
  - Planned new summary: "On macOS each display is identified by its CoreGraphics UUID, so a window reopens on the
    display it was last ordinary or maximized on while that is connected, and otherwise on the primary one (gap for a
    display without a UUID in detail)."
  - Planned detail alignment:
    > On macOS GPUI reports every display at the origin and a window's position relative to the display it is on, and
    > opens a window on the primary display unless told otherwise. A position therefore means something only together
    > with its display. The app saves the display's UUID with the frame and names that display when it opens the window.
    > A settled maximized report updates the remembered display while keeping the ordinary rectangle; a fullscreen
    > report, or a maximized one from a display without a UUID, changes neither.
    >
    > Gap: a display whose UUID macOS does not give cannot be remembered. A window last on one keeps the display and
    > origin remembered before it (updating only its size), or uses the primary display when no display was remembered.
  - Planned `enforced_by`: list the PR 2 tests in `crates/gui/farhelm-gui/src/desktop/tests.rs` (display targeting and
    enumeration/mapping), the `window_state.rs` keeper tests (connected, disconnected, and drag-then-zoom/maximized-move
    cases), and `review`.

Also update history and routing in the owning PRs:

- **`spec-lore/HISTORY.md`** ("Desktop app chrome", PR 1 for size fallback, extended in PR 2 for macOS display restore):
  record the dated entry for `R-PQG7D` and `R-81K6B` noting that a fitting saved size is kept and centered when only the
  display or position is unusable (including behind a maximized window, updating the 2026-12-24 decision's "safe size
  behind it" while keeping maximized reopen unchanged) and on macOS the window returns to its last display.
- **`spec-lore/crates/farhelm-desktop/HISTORY.md`** ("The saved window frame", PR 1 for size fallback, completed in PR 2
  for `R-19MF7`, `R-TFCB6`, `R-CXWY8`, `R-R7VWC`): record closing the primary-display-only gap, preserving usable saved
  sizes on fallback, and adding the optional display UUID within version 3.
- **`CONTRACT/index.md`** (PR 2): add the `window-frame-facts` `[[trigger]]` on
  `paths = ["crates/gui/farhelm-gui/src/desktop.rs"]` opening `["crates/farhelm-desktop/INTERNALS.md"]` with
  `question = "Does this change which display, position trust, or window state the window side reports, or where it opens the window, which the desktop crate's frame keeper decides from?"`.

### Concern checklist

Root `INTERNALS.md` concern triggers:

- **`R-3BX7G` (supervisor wire):** No. No helm–supervisor wire messages, framing, hello, grid, direct-agent stream, or
  stored launch changes.
- **`R-6D400` (terminal and agent host wire):** No. No changes to terminal-host or agent-host wire, client tags,
  adoption/replay, or checkpoints.
- **`R-RDJKN` (release site and web):** No. No changes to update feeds, release site, or feedback endpoint.
- **`R-ZM4W8` (persisted state):** Yes — opened `CONTRACT/durability-and-upgrades.md`,
  `crates/farhelm-desktop/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`,
  `crates/farhelm-helm/src/store/CONTRACT.md`, `crates/farhelm-supervisor/src/store/CONTRACT.md`, and
  `CONTRACT/settings-and-preferences.md`. `desktop-window.json` gains an additive optional `display` UUID string field
  under `WINDOW_STATE_VERSION = 3`; existing v3 records deserialize unchanged (`display: None`, targeting primary on
  macOS and unchanged on Wayland), v2 records stay rejected, and older v3 builds ignore the unknown field safely.
  `desktop-window.json` is in neither database and is never exported (`R-YDKKK`, `R-CC2S1`).
- **`R-QMPWJ` (running sessions):** No. Running sessions and resumed conversations are untouched.
- **`R-C5698` (installer and updater layout):** No. No changes to installer, updater, Mac bundle layout, or release
  site.

Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):

- **Older/newer component format or default change:** Yes (`desktop-window.json` optional `display` field under v3;
  additive and backward-compatible; pinned by `window_state.rs` unit tests; no snapshot fixture). Opened
  `CONTRACT/durability-and-upgrades.md`, `crates/farhelm-desktop/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`,
  `crates/farhelm-helm/src/store/CONTRACT.md`, `crates/farhelm-supervisor/src/store/CONTRACT.md`, and
  `CONTRACT/settings-and-preferences.md`.
- **What survives a restart:** Yes (saved macOS display identity now survives desktop restarts and Restart to update,
  and a fitting saved size survives monitor disconnection, resolution changes, or off-edge positions). Opened
  `CONTRACT/desktop-chrome-and-ui.md`, `crates/farhelm-desktop/INTERNALS.md`, `crates/gui/farhelm-gui/CONTRACT.md`.
- **Installer/updater layout, Mac bundle, release site:** No.
- **CLI surface agents are taught or terminal view:** No.
- **Outbound connection, credential flow, trust decision, or destructive action:** No.
- **Per-harness or per-provider branch outside maps:** No.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Not applicable — no interactive
  UI action is added or changed; window frame tracking and restoration are passive lifecycle hooks.

Execution-time review: run the single whole-stack spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", step 11, and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
