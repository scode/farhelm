# Support Home, End, and type-ahead navigation across remaining menus and dropdowns

**Executor effort:** `Small` — Two focused GUI keyboard-navigation PRs building directly on existing patterns
(`layers::panel` + `focus::walk` and type-ahead in `launcher/view/host_picker.rs`), with no wire, schema, or protocol
changes, no `actions.rs` edits, mostly deletions at per-menu call sites, and targeted headless GPUI tests.

## Goal

Fix `efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md` so every standard open menu and dropdown honors
`Home` and `End` automatically, and choice dropdowns (`Select`) let keyboard users jump to an option by typing its
leading characters:

1. **Shared `Home` and `End` in `layers::panel`**: Handle unmodified `Home` and `End` once in `layers::panel`
   (`crates/gui/farhelm-gui/src/layers.rs`), delegating to a new `focus::step_edge` helper
   (`crates/gui/farhelm-gui/src/focus.rs`) that reuses `focus::walk` so every menu panel and dropdown list jumps to its
   first or last focusable choice (skipping unavailable dropdown options and scrolling the destination into view). This
   covers the host menu (`hosts/menu.rs`), the Help menu (`help_menu.rs`), the template shortcut menu
   (`templates/dialog.rs`, `KeyMenu`), the update menu (`update_readout/view.rs`, `UpdateMenu`), every choice dropdown
   (`components/select.rs`), submenus (`components/submenu.rs`), the microphone menu (`voice/overlay.rs`), the all-tabs
   list (`terminal/set.rs`), the transcript link menu (`direct_agent/view/web_menu.rs`), and the session, group, sort,
   marked-session, and split menus without requiring per-menu wiring. Because prompt setting menus
   (`direct_agent/view/settings_menu.rs`) build on `layers::surface` rather than `layers::panel`, they keep their
   existing `Home` and `End` explanation scrolling (`R-W4PPP`, `R-4QMTF`, `R-2ZY9Q`) with no opt-out or special case. In
   the all-tabs list (`terminal/set.rs`), override `End` so it lands on the last tab's row rather than its Close button
   (`R-HGHZ2`). Retire the now-redundant `components::home_end_keys` helper and remove its six per-menu `.on_key_down`
   call sites.
2. **Type-ahead navigation in choice dropdowns (`Select`)**: Add a shared pure prefix-matching helper
   (`crates/gui/farhelm-gui/src/components/typeahead.rs`) and wire it into `Select` and `SelectList`
   (`crates/gui/farhelm-gui/src/components/select.rs`) as well as `launcher/view/host_picker.rs` so both controls share
   one matcher. Typing non-space printable characters on an open or closed choice dropdown jumps the highlight to the
   first available option starting with the typed case-insensitive prefix (for example, typing `08` in Settings →
   Notifications quiet hours jumps straight from `22:00` to `08:00`), restarting after a 1-second pause and cycling on a
   repeated letter when no option starts with the longer prefix, without committing until `Enter` or `Space`.

### Acceptance criteria

1. **Two reviewable draft PRs** in one linear stack based on `main@origin` (bookmarks
   `plan/shared-menu-keyboard-nav/01-shared-menu-home-end` and `plan/shared-menu-keyboard-nav/02-select-typeahead`).
2. **PR 1 (`plan/shared-menu-keyboard-nav/01-shared-menu-home-end`)**:
   - `layers::panel` (`crates/gui/farhelm-gui/src/layers.rs`) adds a single `.on_key_down` listener that catches
     unmodified `"home"` and `"end"`, stops propagation, and calls `focus::step_edge(true/false, window, cx)`.
     `actions.rs` is untouched, and prompt setting menus (`direct_agent/view/settings_menu.rs`) keep their `Home`/`End`
     scrolling (`R-W4PPP`, `R-4QMTF`, `R-2ZY9Q`).
   - `focus::step_edge(first: bool, window, cx)` (`crates/gui/farhelm-gui/src/focus.rs`) checks
     `layers::trap(window, cx)` (returning early when focus is not inside the topmost trapping layer), saves the
     starting focus and `pointer_landing` (`R-RC5MA`), positions at `trap` (`Move::To(&trap)`), reuses
     `walk(first, true, window, cx)` rather than duplicating its loop, restores the starting focus if the layer has no
     tab stops, restores `pointer_landing` if focus landed back on the same item, calls
     `layers::close_unentered_submenu(window, cx)`, and calls `reveal_focused(window, cx)`.
   - Modified `Home` or `End` (such as `Shift+Home`) leaves menu focus unchanged.
   - `AllTabsMenu` (`crates/gui/farhelm-gui/src/terminal/set.rs`) adds a `.capture_key_down` listener for unmodified
     `"end"` to its own panel, keeping its rows as the panel's direct children (its `scroll_to_item` reveal indexes
     them). The listener stops propagation and focuses the last listed shell tab's row handle (or the main terminal row
     when no shell tabs exist) via `focus::focus_in_layer` (including while the set is inert, matching `Home` and arrow
     navigation), so `End` never lands on a shell's Close button (`R-HGHZ2`).
   - `components::home_end_keys` is removed from `components/menu_keys.rs` and `components/mod.rs`, and its six per-menu
     call sites (`components/submenu.rs`, `session_list/menu.rs` row and group menus, `session_list/order.rs`,
     `session_list/marking.rs`, `session_pane/header.rs`) and now-unused fields/tracking (`Submenu::end`, unused handle
     tracking in `marking.rs`) are cleaned up, with comments updated in `focus.rs`, `layers.rs`, `terminal/set.rs`,
     `menu_keys.rs`, `components/mod.rs`, `session_list/menu.rs`, `session_list/order.rs`, `session_list/marking.rs`,
     and `session_pane/header.rs`.
   - Tests verify:
     - `components/tests/menu_keys.rs`: `TwoItems` uses `layers::panel(cx)` alone (no `home_end_keys`) and verifies
       `Home`, `End`, and unmodified-only behavior (`Shift+Home` leaves focus put).
     - `focus_tests.rs`: `Home`/`End` inside a menu trap skips `tab_stop(false)` items, scrolls into view inside a
       `focus::scroll_region`, closes an unentered submenu when used in the parent menu, and stays inside an entered
       submenu.
     - `hosts/menu/tests.rs`: regression test for `Home` and `End` in a previously missing menu (host menu).
     - `terminal/set/tests.rs`: in the all-tabs list with multiple shell tabs, `Home` focuses the main terminal row,
       `End` focuses the last shell tab's row (not its Close button), `Enter` switches to that tab rather than closing
       it, and opening the list with more tabs than fit and a late tab shown draws that tab's row whole inside the list.
     - `components/tests/select.rs`: `Home` and `End` in `SelectList`, including skipping unavailable options and
       scrolling a 24-hour quiet-hours list.
     - Existing `direct_agent::tests::strip`, split-menu, and session-menu tests continue to pass unchanged.
   - Adds `R-NEW-MENU-HOME-END` (minted with `scripts/spec-for new-id`, with concrete `test:<path>::<name>`
     `enforced_by` entries for the PR 1 tests) to `CONTRACT/keyboard-focus.md`, pins that minted ID in
     `implements_rules` of `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, and adds a changelog fragment under
     `releasing/changelog.d/`.
3. **PR 2 (`plan/shared-menu-keyboard-nav/02-select-typeahead`)**:
   - Introduces `crates/gui/farhelm-gui/src/components/typeahead.rs` (`Typeahead`, `TYPEAHEAD` = 1 second via
     `crate::ticker::wall_now`, and `typeahead_char` accepting single non-control, non-space printable characters with
     no `control`/`alt`/`platform`/`function` modifiers).
   - Matching behavior: extends the accumulated lowercase prefix while within 1 second (capped at the longest candidate
     name), checks the combined prefix first across choosable options (`Some(name)`, skipping `None` entries) so doubled
     prefixes like `"00"` or `"22"` match `"00:00"` / `"22:00"` rather than jumping past them, and falls back to cycling
     strictly after the current index on a repeated key when `previous` is one or more whole copies of the lowercased
     `letter` (comparing whole folded keys rather than characters, so `İ` still cycles) and no candidate matches the
     longer prefix. Both matched and unmatched type-ahead keys update the stored prefix by the matcher's own rule.
   - `Select` (`crates/gui/farhelm-gui/src/components/select.rs`):
     - Closed control: a non-held printable type-ahead character (`ClosedKey::Typeahead`) opens the list through
       `Opening::open(Some(letter), window, cx)` (reusing the single opener path including `before_open`), seeds the
       open list's `Typeahead` state, starts focus on the first matching available option (falling back to
       `SelectList::start()` when nothing matches), records that starting handle as `reveal_target` so the first frame
       scrolls the matched option (not the previously chosen option) into view (skipping the deferred
       `focus::reveal_control` if focus has already left `reveal_target` before it runs), and does not fire `on_choose`.
       `Space`, `Up`, `Down`, `Alt+Up`, `Alt+Down`, and `Enter` keep their existing behavior (`R-YPHS5`, `R-PPBCM`,
       `R-YPT41`).
     - Open `SelectList`: a non-held printable type-ahead character stops propagation, determines the currently focused
       option index in `window`, runs `self.typeahead.advance` over `self.choices.entries` (passing `None` for
       unavailable entries and `Some(entry.label.accessible_text())` for available entries), and on a match moves focus
       via `focus::focus_in_layer` using a `.tab_stop(true)` clone of the target handle (`R-FZ5CF`, `R-7MSZ7`, scrolling
       the match into view) without firing `on_choose`. No `last_typeahead_focus` tracking is added; the 1-second pause
       restarts the prefix cleanly without racing deferred focus moves. `Space` and `Enter` still choose the focused
       option; `Escape` still closes unchanged; unavailable options are skipped.
     - Updates `components/select.rs` module docs (removes `"Typing a letter to jump to an option is not built."`),
       updates `closed_key`'s doc comment to describe type-ahead opening the list, and updates `key_tests`.
   - `launcher/view/host_picker.rs` delegates its prefix matching to `components::Typeahead` and
     `components::typeahead_char`, passing `Some(name)` for every choice (including unavailable hosts, preserving
     `R-D5KC3`), ignoring held repeats on type-ahead letters (consistent with `Select` and host-picker `Enter`/`Space`),
     keeping its existing `self.host_picker.typeahead.clear()` on arrows/Home/End/close and when a letter arrives while
     the list is closed, and updating its module docs and `type_ahead` doc comment to reflect prefix-first matching
     before repeated-letter cycling (`R-VEBV5`).
   - Tests cover:
     - `components/typeahead.rs`: unit tests pinning `"08"`, `"00"`, `"22"`, repeated-letter cycling (`"a"`, `"a"`,
       `"a"`), `İ` typed twice cycling between two options, case-insensitivity, 1-second expiry boundary, longest-name
       cap, unmatched prefix retention, and skipping `None` entries.
     - `components/tests/select.rs`: open and closed `Select` type-ahead (`"08"` and `"00"` in a 24-hour quiet-hours
       list, including typing `"0"` and `"8"` on a closed dropdown with no frame drawn between them per `R-G9FHQ`,
       case-insensitive letters, repeated-letter cycling, 1-second timeout restart via ticker clock, unmatched prefix
       leaving focus put and blocking a follow-up letter within 1 second until timeout, skipping unavailable options,
       first-frame scroll reveal on closed-dropdown type-ahead open, `Escape` cancelling unchanged, and `Enter`/`Space`
       committing the jumped option once).
     - `launcher/view_tests.rs`: host picker tests covering doubled-letter prefix matching (e.g. `aardvark` and `alpha`
       staying on `aardvark` on `a`, `a`) and repeated-letter cycling when no host starts with the doubled prefix (e.g.
       `alpha` and `atlas` cycling to `atlas` on `a`, `a`), while all existing host-picker tests keep passing.
   - Adds `R-NEW-SELECT-TYPEAHEAD` to `CONTRACT/keyboard-focus.md`, adds `R-NEW-TYPEAHEAD` to
     `crates/gui/farhelm-gui/src/components/CONTRACT.md` (minting both IDs with `scripts/spec-for new-id`), and updates
     `R-VEBV5` in `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`, each with concrete `test:<path>::<name>`
     `enforced_by` entries.
   - Updates the changelog fragment added in PR 1 (per `AGENTS.md`, "Changelog fragments"), removes
     `efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md`, removes its bullet from
     `efforts/user-experience-tweaks/INDEX.md` and decrements the **Keyboard and accessibility** count, and removes this
     plan's `TODO.md` entry.
4. **Effort brief and docs fences respected**:
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan — leave `Status:`, direction, existing
     decisions, `## Review of shared-menu-keyboard-nav`, and any new TODOs to plan review; reassess the effort in the
     delivery report per `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"").
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages").

## Decisions already made

- **Handle `Home` and `End` once in `layers::panel` + `focus::step_edge`**: Every menu panel and choice dropdown in
  Farhelm builds on `layers::panel(cx)`, whereas prompt setting menus (`direct_agent/view/settings_menu.rs`) build on
  `layers::surface` with `actions::MENU_CONTEXT` directly so `Home` and `End` can scroll their explanation (`R-W4PPP`,
  `R-4QMTF`, `R-2ZY9Q`). Handling unmodified `Home`/`End` in `layers::panel` (calling `focus::step_edge`, which reuses
  `focus::walk`) gives every standard menu and dropdown `Home`/`End` automatically, keeps `actions.rs` and prompt
  setting menus untouched with no opt-out, preserves dispatch order, and retires `components::home_end_keys`.
- **Keep all-tabs `End` on the last tab row**: In the all-tabs list (`terminal/set.rs`), each shell row has a Close
  button stop beside it (`R-CVYYR`, `R-HGHZ2`). Overriding `End` inside `AllTabsMenu` to focus the last tab row ensures
  `End` then `Enter` switches to the last tab rather than prompting to close (or immediately closing) it.
- **Match `HostPicker`'s non-committing type-ahead convention and share one matcher**: Typing on either a closed or open
  `Select` jumps the highlight without calling `on_choose` until `Enter` or `Space`, avoiding spurious intermediate
  writes or discarding draft state on single-character prefixes (matching `launcher/view/host_picker.rs`, `R-D5KC3`,
  `R-1H5PE`). `Space` is excluded from type-ahead so it always opens a closed `Select` and commits in an open
  `SelectList` (for example, typing `08` then `Space` immediately selects `08:00`). Both `Select` and `HostPicker` share
  one pure `components::Typeahead` matcher with prefix-first matching before repeated-letter cycling so doubled prefixes
  like `"00"` and `"22"` match `"00:00"` and `"22:00"` while repeated letters like `"aa"` still cycle when no option
  starts with `"aa"` (updating `R-VEBV5` in `launcher/INTERNALS.md`). `SelectList` relies on the 1-second timeout to
  restart the prefix rather than adding a `last_typeahead_focus` tracker that can race deferred focus moves.
- **Prior triage history**: `TRIAGE_OUTCOMES_ARCHIVE.md` recorded an earlier `discard` on 2026-12-24 before the
  whole-product UX review re-recorded `some-menus-ignore-home-and-end` and the maintainer explicitly scheduled it in
  this wave; the current scheduling supersedes that archive note with no open conflict.
- **Execution mode**: Explicit `no-workhorse` mode.
- **Per-PR review gate**: Option 4 — a single fresh-context agent with the general charter on **`gpt-6.3-astra` at
  `medium` reasoning effort** (no skill).

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort finding**: `efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md` and the effort
  brief's scope constraints (`efforts/user-experience-tweaks.md`).
- **Binding repository constraints**:
  - `CONTRACT/keyboard-focus.md` (`R-9GM3R`, `R-N1BTB`, `R-G9FHQ`, `R-714H9`, `R-ZGVYP`, `R-SDZ3R`, `R-W4PPP`,
    `R-HHRNV`, `R-DK175`, `R-KR9GC`, `R-FSJA7`, `R-2805S`, `R-REG31`, `R-9K1CK`, `R-Y35VV`)
  - `CONTRACT/session-view.md` (`R-TB8SP`)
  - `CONTRACT/terminal-tabs.md` (`R-HGHZ2`)
  - `CONTRACT/launcher-composer.md` (`R-D5KC3`, `R-YPHS5`)
  - `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-J71VR`, `R-XBPQ5`, `R-GTEKC`, `R-V4D20`, `R-895Y0`, `R-FZ5CF`,
    `R-4XB1H`, `R-8GH0R`, `R-QA2VK`, `R-HS3P1`, `R-VWZ6A`, `R-BKMZE`, `R-R3P45`, `R-AMSNJ`, `R-MGT79`, `R-RQADB`,
    `R-RW94D`) and `crates/gui/farhelm-gui/src/focus/INTERNALS.md` (`R-TJPYT`, `R-SDZDW`, `R-7MSZ7`, `R-3R00D`,
    `R-RP3S2`)
  - `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-X7RG1`, `R-56JNK`, `R-PQ8Y1`, `R-RC5MA`)
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-BHA03`, `R-3K9DF`, `R-2ZY9Q`, `R-4QMTF`, `R-8AQQD`,
    `R-PPBCM`, `R-FD7CR`, `R-YPT41`, `R-CEG08`, `R-7SK9F`)
  - `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-CVYYR`)
  - `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (`R-FXEER`, `R-88QMK`, `R-VEBV5`, `R-1H5PE`)
  - `.agents/spec-compliance-review.md`, "Short UI operations"
  - `website/AGENTS.md`, "Regular changes do not edit docs pages"
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
- **Planner-proposed implementation choices**:
  - Handling unmodified `Home`/`End` in `layers::panel` via `focus::step_edge`, which positions at `trap` and reuses
    `focus::walk(first, true, window, cx)`.
  - Overriding unmodified `End` in `AllTabsMenu` with a capture-phase listener (`.capture_key_down`) on the panel
    itself, so it runs before `layers::panel`'s bubble listener and the rows stay direct children of the scrolling
    panel.
  - Supporting type-ahead on both closed and open `Select` through one
    `Opening::open(initial_letter: Option<&str>, ...)` path and storing `reveal_target` on `SelectList` so first-frame
    reveal scrolls the type-ahead match into view.
  - Extracting `components/typeahead.rs` and reusing it in both `components/select.rs` and
    `launcher/view/host_picker.rs`.

### Existing mechanisms reused or generalized

- `crates/gui/farhelm-gui/src/layers.rs`: `layers::panel(cx)` (used by every standard menu and choice dropdown, and not
  by prompt setting menus).
- `crates/gui/farhelm-gui/src/focus.rs`: `layers::trap`, `apply`, `walk`, `reveal_focused`,
  `layers::close_unentered_submenu`, `focus::focus_in_layer`, and `pointer_landing` preservation from `step`.
- `crates/gui/farhelm-gui/src/ticker.rs`: `ticker::wall_now(cx)` (test-controlled clock for the 1-second type-ahead
  window).
- `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs`: existing 1-second case-insensitive type-ahead semantics
  generalized into `components::Typeahead`.

### PR slicing (2 bite-sized draft PRs, linear stack)

1. **PR 1 (`plan/shared-menu-keyboard-nav/01-shared-menu-home-end`) — Shared `Home` and `End` in `layers::panel`**:
   - In `crates/gui/farhelm-gui/src/focus.rs`:
     - Add `pub(crate) fn step_edge(first: bool, window: &mut Window, cx: &mut App)`:
       - Check `let Some(trap) = layers::trap(window, cx)` and return early if `!trap.contains_focused(window, cx)`.
       - Save `start = window.focused(cx)`, `focus_state = state(window, cx)`, and `pointer_landing` (matching `step`).
       - Move to `trap` (`apply(Move::To(&trap), window, cx)`), then call `walk(first, true, window, cx)`.
       - If focus stayed on `trap` (an empty layer with zero tab stops), restore `start` when `Some`.
       - Restore `pointer_landing` if focus landed back on the same control (`R-RC5MA`), call
         `layers::close_unentered_submenu(window, cx)`, and call `reveal_focused(window, cx)`.
     - Update `focus.rs` module docs on scrolling into view to mention Home and End alongside Tab, Shift+Tab, and a
       menu's arrows (cite rule IDs rather than restating cross-cutting contracts).
   - In `crates/gui/farhelm-gui/src/layers.rs`:
     - In `layers::panel(cx)`, add `.on_key_down` that checks `!event.keystroke.modifiers.modified()` and matches
       `"home"` -> `first = true` / `"end"` -> `first = false`, calls `cx.stop_propagation()`, and calls
       `focus::step_edge(first, window, cx)`.
     - Update `layers::panel` doc comment to note that Up, Down, Home, and End navigate its items (citing
       `R-NEW-MENU-HOME-END`).
   - In `crates/gui/farhelm-gui/src/terminal/set.rs`:
     - In `AllTabsMenu::render`, determine `last_tab` (the last listed shell tab's row focus handle, or `self.agent`
       when `tabs` is empty; both already carry `.tab_stop(true)`). Add `.capture_key_down` to the list's own
       `layers::panel(cx)` for unmodified `"end"`: call `cx.stop_propagation()` and move focus via
       `focus::focus_in_layer(&last_tab, &Mark::take(cx), window, cx)` (without an `!inert` guard, since inert rows stay
       focusable for `Home`, `Up`, and `Down`). The capture phase runs before the shared panel's bubble listener. Do not
       wrap `rows`: `self.scroll.scroll_to_item` finds the shown tab's row by its index among the panel's direct
       children. Update `AllTabsMenu`'s doc comment to note `Home`/`End` and why `End` skips the Close buttons.
   - Retire `home_end_keys` and remove redundant per-menu listeners:
     - Remove `home_end_keys` from `crates/gui/farhelm-gui/src/components/menu_keys.rs` and its re-export from
       `crates/gui/farhelm-gui/src/components/mod.rs` (update module docs in both files).
     - Remove `.on_key_down(home_end_keys(...))` and clean up now-unused imports/fields/comments in:
       - `crates/gui/farhelm-gui/src/components/submenu.rs` (remove unused `Submenu::end` field if no longer read)
       - `crates/gui/farhelm-gui/src/session_list/menu.rs` (row menu and group menu)
       - `crates/gui/farhelm-gui/src/session_list/order.rs`
       - `crates/gui/farhelm-gui/src/session_list/marking.rs` (remove unused focus tracking kept only for
         `home_end_keys`)
       - `crates/gui/farhelm-gui/src/session_pane/header.rs`
   - Tests:
     - Update `crates/gui/farhelm-gui/src/components/tests/menu_keys.rs` so its `TwoItems` menu uses `layers::panel(cx)`
       alone (no `home_end_keys`), verifying `Home`, `End`, and unmodified-only behavior (`Shift+Home` leaves focus
       put).
     - Add tests in `crates/gui/farhelm-gui/src/focus_tests.rs` verifying `Home`/`End` inside a menu trap: skips
       `tab_stop(false)` items, scrolls into view inside a `focus::scroll_region`, closes an unentered submenu when used
       in the parent menu, and stays within an entered submenu.
     - Add a focused `Home`/`End` regression test in `crates/gui/farhelm-gui/src/hosts/menu/tests.rs` for a previously
       missing menu.
     - Add tests in `crates/gui/farhelm-gui/src/terminal/set/tests.rs` verifying that in an all-tabs list with multiple
       shells, `Home` focuses the main terminal row, `End` focuses the last shell tab's row (not its Close button),
       `Enter` switches to that tab rather than closing it, and opening the list with more tabs than fit and a late tab
       shown draws that tab's row whole inside the list.
     - Add `Home`/`End` tests in `crates/gui/farhelm-gui/src/components/tests/select.rs` covering jumping to first/last
       available option, skipping unavailable options, and scrolling a 24-hour quiet-hours list.
   - Spec & changelog:
     - Mint an ID with `scripts/spec-for new-id`, add `R-NEW-MENU-HOME-END` in `CONTRACT/keyboard-focus.md` per
       `### Must change` (with concrete `test:<path>::<name>` `enforced_by` entries pointing to the PR 1 tests), and add
       that minted ID to `implements_rules` in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`.
     - Add a changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/shared-menu-keyboard-nav/02-select-typeahead`) — Shared `Typeahead` helper and `Select` type-ahead**:
   - Create `crates/gui/farhelm-gui/src/components/typeahead.rs` (re-exported crate-internally from
     `crates/gui/farhelm-gui/src/components/mod.rs`):
     - `pub(crate) const TYPEAHEAD: Duration = Duration::from_secs(1);`
     - `pub(crate) fn typeahead_char(keystroke: &Keystroke) -> Option<&str>` — returns the single printable non-control,
       non-space character from `keystroke.key_char` when none of `control`, `alt`, `platform`, or `function` are held
       (excluding `"enter"`, `"space"`, `"tab"`, `"escape"`).
     - `#[derive(Default)] pub(crate) struct Typeahead` storing `typed: Option<(String, SystemTime)>` with:
       - `pub(crate) fn clear(&mut self)`
       - `pub(crate) fn advance<'a>(&mut self, letter: &str, now: SystemTime, current: Option<usize>, candidates: &[Option<&'a str>]) -> Option<usize>`:
         - Reads previous prefix if `now.duration_since(at).unwrap_or_default() <= TYPEAHEAD`, else empty.
         - Lowercases `letter` and forms `combined = format!("{previous}{letter}")`.
         - Searches `candidates` (skipping `None` entries, comparing `name.to_lowercase().starts_with(...)`) from index
           `0` for `combined`.
         - If `combined` matches nothing and `previous` is one or more whole copies of the lowercased `letter` (compare
           whole folded keys, not characters: `İ` lowercases to two), cycle strictly after `current` (wrapping around)
           for `letter` and store `letter` as the kept prefix.
         - Otherwise keeps `combined` if its length does not exceed the longest candidate name (else keeps `previous`),
           matching `HostPicker`'s existing prefix bound, on both matched and unmatched keys.
     - Add unit tests in `components/typeahead.rs` pinning `"08"`, `"00"`, `"22"`, repeated-letter cycling (`"a"`,
       `"a"`, `"a"`), `İ` typed twice cycling between two options, case-insensitivity, 1-second expiry boundary,
       longest-name cap, unmatched prefix retention, and skipping `None` entries.
   - In `crates/gui/farhelm-gui/src/components/select.rs`:
     - Extend `ClosedKey` with `Typeahead` (returned when `!held` and `typeahead_char(keystroke).is_some()`). Update
       `closed_key`'s doc comment to describe type-ahead opening the list and update `key_tests`.
     - Generalize `Opening::open(&self, initial_letter: Option<&str>, window: &mut Window, cx: &mut App)` rather than
       adding a duplicate opener method: after `before_open` and creating `SelectList`, if `initial_letter` is
       `Some(letter)` call `list.seed_typeahead(letter, cx)` to pick the initial `.tab_stop(true)` option handle
       (falling back to `list.start()` if unmatched); record that starting handle on `SelectList::reveal_target` so the
       first-frame `focus::reveal_control` scrolls the matched option into view (skipping the deferred
       `focus::reveal_control` if focus has already left `reveal_target` before it runs); open the popover without
       calling `on_choose`.
     - Add `typeahead: Typeahead` and `reveal_target: Option<FocusHandle>` to `SelectList` (no `last_typeahead_focus`
       field).
     - On `SelectList`'s panel in `Render::render`, add `.on_key_down` that handles `!event.is_held` and
       `typeahead_char(&event.keystroke)`: stops propagation, determines the currently focused option index in `window`,
       runs `self.typeahead.advance` over `self.choices.entries` (passing `None` for unavailable entries and
       `Some(label)` via `entry.label.accessible_text()` for available entries), and on a match moves focus via
       `focus::focus_in_layer(&target.clone().tab_stop(true), &Mark::take(cx), window, cx)` (`R-FZ5CF`, `R-7MSZ7`).
     - Update `components/select.rs` module docs (remove `"Typing a letter to jump to an option is not built."` and
       document type-ahead alongside `Home`/`End`, citing rule IDs rather than restating cross-cutting contracts).
   - In `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs`:
     - Replace `HostPicker::typed` and its inline prefix-matching logic in `Launcher::type_ahead` with
       `components::Typeahead` and `components::typeahead_char`, passing `Some(name)` for every choice (including
       unavailable hosts, preserving `R-D5KC3`), ignoring held repeats (`if event.is_held { return; }`), and keeping
       `self.host_picker.typeahead.clear()` on arrows/Home/End/close and when a letter arrives while the list is closed.
     - Update `host_picker.rs` module docs and `Launcher::type_ahead` doc comment to describe prefix-first matching
       before repeated-letter cycling (`R-VEBV5`, `R-NEW-TYPEAHEAD`).
   - Tests:
     - In `crates/gui/farhelm-gui/src/components/tests/select.rs`: verify open-list and closed-control type-ahead
       (`"08"` and `"00"` in a 24-hour quiet-hours list, typing `"0"` and `"8"` on a closed dropdown with no frame drawn
       in between per `R-G9FHQ`, case-insensitive letter prefix, repeated-letter cycling across matching options,
       skipping unavailable options, 1-second timeout restart via `ticker` clock, unmatched prefix leaving focus put and
       retaining the unmatched prefix within 1 second, first-frame scroll reveal on closed-dropdown type-ahead open,
       `Escape` closing without calling `on_choose`, and `Enter`/`Space` committing the jumped option once).
     - In `crates/gui/farhelm-gui/src/launcher/view_tests.rs`: add host picker tests for doubled-letter prefix matching
       (`aardvark` and `alpha`, typing `a`, `a` matches `aardvark`) and repeated-letter cycling when no host starts with
       the doubled prefix (`alpha` and `atlas`, typing `a`, `a` cycles to `atlas`).
   - Spec, changelog, and cleanup:
     - Mint IDs with `scripts/spec-for new-id` and add `R-NEW-SELECT-TYPEAHEAD` in `CONTRACT/keyboard-focus.md` and
       `R-NEW-TYPEAHEAD` in `crates/gui/farhelm-gui/src/components/CONTRACT.md`, and update `R-VEBV5` in
       `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`, per `### Must change` (with concrete `test:<path>::<name>`
       `enforced_by` entries).
     - Update PR 1's changelog fragment under `releasing/changelog.d/` so one fragment covers both PRs.
     - Remove `efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md`, remove its entry from
       `efforts/user-experience-tweaks/INDEX.md` (decrementing **Keyboard and accessibility**), and remove this plan's
       `TODO.md` entry.

### Validation approach

Follow `.agents/test-evidence.md` and the applicable check entries in `.agents/validation.md`: record runtime tests
through `python3 scripts/record-test-run.py`, run targeted `farhelm-gui` nextest filters covering `components::tests`,
`components::typeahead`, `components::select::key_tests`, `focus_tests`, `layers_tests`, `hosts::menu::tests`,
`terminal::set::tests`, `direct_agent::tests::strip`, `session_list::menu_tests`, `session_pane::header_tests`, and
`launcher::view_tests`, run `cargo clippy` / `scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py` on
changed Rust tests, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and
`dprint check` on changed Markdown files.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, binding `Home`/`End` in
`actions::MENU_CONTEXT`, adding a new layer kind, changing `Select::on_choose` to fire while closed, adding a focus
listener for prefix resets, or keeping two separate type-ahead implementations), run one fresh-context planning review
at your own model and effort with this charter:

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

Supply the request, settled decisions, outline, current diff, and proposed departure (what changed, why it is necessary,
and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require reassessing
its necessity before another repair round. A close reuse-versus-duplication call that stays within agreed scope is a
routine fork: decide it after reassessment and log it as `DECISION`. Keep any same-model sub-agents on bounded units
inside the outline; if a sub-agent discovers an unapproved new mechanism mid-unit, it leaves that part unimplemented and
reports the dependency back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`.
The checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout if the nearest one fails). A checkout
matches when any of its remotes points at `scode/farhelm` (compared by host, owner, and name; SSH and HTTPS match, with
or without `.git`).

Before doing anything else — before touching any record or log — confirm that the nearest checkout matches
`scode/farhelm`. If it does not, stop immediately, write nothing (no log), and tell the caller to start from a checkout
of `scode/farhelm`. Every project file path in this goal file is relative to the executing checkout's root.

## Resume protocol

The working log is the plan's record `plan/shared-menu-keyboard-nav` (`log.md` in the directory printed by
`cargo xtask records path plan/shared-menu-keyboard-nav`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/shared-menu-keyboard-nav/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
(including step 7's fresh-context resume check sub-agent) before continuing; never start over and never inspect another
holder's checkout or scratch directory (handoff notes live in the record's `notes/` directory). If neither exists, this
is a fresh start.

## Execution mode

Explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because
no-workhorse mode was explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file
is the express instruction to stop it.

Sub-agents at your own model and effort are allowed at your judgment when likely to finish sooner without costing
quality (for example, parallel read-only checks or isolated implementation splits in separate worktrees or jj workspaces
that you merge back; you still own the `jjstack` stack and every PR). Launch sub-agents natively when available, or
through `scode-harness-shellout` when a required model is unavailable natively.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and delivery reports, whole-stack spec-compliance review, and the user-facing text review if any user-visible
wording changes), the per-PR review gate (which keeps its demanded model and effort), and scope reassessment (at your
own model and effort) are required and exempt from any delegation ban.

## PR discipline

Build a linear stack of two reviewable draft PRs using the `jjstack` skill. Set up the stack base per
`plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh start, or the plan's own open PRs
rebased once onto `main@origin` on resume; never another plan's PRs; never rebase mid-stack or before delivery per steps
6, 8, and 11).

Name bookmarks `plan/shared-menu-keyboard-nav/<nn>-<short-name>` matching the PR slicing above. PRs stay drafts; never
mark a PR ready and never merge. If a PR in the stack (including one pushed by an earlier run) needs correction,
restructure that PR in place rather than stacking a fixup PR on top, and avoid churn across PRs. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `website/src/content/docs/`, or
`scripts/docs-shots/`. Before every push, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm
your claim id via `queue status`, push records before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing any PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort** (Option 4 — explicit demand, no skill).
Launch natively if your harness supports `gpt-6.3-astra` at `medium` reasoning effort natively, or through
`$scode-harness-shellout` otherwise; `$scode-harness-shellout` owns the launch mechanics (do not invent an ad-hoc shell
command).

Pass the reviewer:

- the executing checkout's root (filled in at run time),
- the commit range or bookmark to review,
- the relevant goal, settled decisions, and acceptance criteria,
- the private output file path in your scratch directory where findings go,
- the full verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- this complete review charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address what the reviewer finds before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do NOT
commission a per-PR spec-compliance review; the unit of spec-compliance review is the whole stack at step 11. Because
this plan changes keyboard behavior only and adds or changes no user-visible in-app wording, step 11's user-facing text
review (`.agents/user-facing-text-review.md`) is not needed unless execution introduces user-visible wording changes.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file**: `farhelm-plan-shared-menu-keyboard-nav-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/shared-menu-keyboard-nav`
  record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification**: In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code**: Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex**: Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it**: On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback**: If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll on a timer or lengthen the interval). If
  `deno` is absent, there is no watchdog and launches stay paused until it is installed.
- **Lifecycle**: Record monitor handles, status and watched paths, and delivery mechanism in the working log and handoff
  notes. On resume, if the status file's heartbeat is fresh, stop the earlier session's monitors (via logged handles or
  the `pid` in the status file) before starting your own, ignore callbacks from earlier runs, and run `check` before the
  first launch. Stop owned monitors when the run ends.

## Decision logging

Record consequential design or implementation decisions in the `plan/shared-menu-keyboard-nav` working log (`log.md`) as
they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if it requires a material scope
expansion, weakened guarantee, omitted required behavior, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the maintainer should know and
possible follow-ups belong in the delivery report, never as questions or blocks.

## Dependencies

Wait for these plans to land on `main` before starting:

- `shared-control-feedback.md` (edits `components/select.rs`, `components/mod.rs`, `components/CONTRACT.md`, and
  `session_pane/header.rs`)
- `chat-transcript-ergonomics.md` (edits `focus.rs`)
- `terminal-input-and-scroll.md` (edits `terminal/set.rs` and `terminal/set/tests.rs`)
- `session-list-nav-switcher.md` (edits `session_list/menu.rs`, `session_list/marking.rs`, and `session_pane/header.rs`)
- `launcher-recents-and-waits.md` (edits `launcher/INTERNALS.md`)
- `dictation-pill-feedback.md` (edits `voice/CONTRACT.md`)

## Done criterion

The goal is achieved when both draft PRs exist in one linear stack on the step-6 base, each has passed its
`gpt-6.3-astra` (`medium`) review gate and required validation checks,
`efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md` is removed with its entry and section count updated
in `efforts/user-experience-tweaks/INDEX.md`, this plan's `TODO.md` entry is removed in the last code PR, and the latest
`## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review and delivering the report
(including effort reassessment) are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan",
step 11); merging is the landing monitor's job.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- **Paths**:
  ```sh
  python3 -B scripts/spec-for \
    CONTRACT/keyboard-focus.md \
    crates/gui/farhelm-gui/src/focus.rs \
    crates/gui/farhelm-gui/src/focus_tests.rs \
    crates/gui/farhelm-gui/src/layers.rs \
    crates/gui/farhelm-gui/src/components/CONTRACT.md \
    crates/gui/farhelm-gui/src/components/mod.rs \
    crates/gui/farhelm-gui/src/components/menu_keys.rs \
    crates/gui/farhelm-gui/src/components/select.rs \
    crates/gui/farhelm-gui/src/components/submenu.rs \
    crates/gui/farhelm-gui/src/components/typeahead.rs \
    crates/gui/farhelm-gui/src/components/tests/menu_keys.rs \
    crates/gui/farhelm-gui/src/components/tests/select.rs \
    crates/gui/farhelm-gui/src/terminal/set.rs \
    crates/gui/farhelm-gui/src/terminal/set/tests.rs \
    crates/gui/farhelm-gui/src/launcher/view/host_picker.rs \
    crates/gui/farhelm-gui/src/launcher/INTERNALS.md \
    crates/gui/farhelm-gui/src/launcher/view_tests.rs \
    crates/gui/farhelm-gui/src/session_list/menu.rs \
    crates/gui/farhelm-gui/src/session_list/order.rs \
    crates/gui/farhelm-gui/src/session_list/marking.rs \
    crates/gui/farhelm-gui/src/session_pane/header.rs \
    crates/gui/farhelm-gui/src/hosts/menu/tests.rs \
    crates/gui/farhelm-gui/src/voice/CONTRACT.md \
    efforts/user-experience-tweaks/some-menus-ignore-home-and-end.md \
    efforts/user-experience-tweaks/INDEX.md \
    TODO.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part desktop-chrome-and-ui`
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part launcher-composer`
  - `python3 -B scripts/spec-for --part terminal-tabs`

### Must honor

- `R-KJ5VF`, `R-0GZCQ` (`CONTRACT/global.md`) and `R-SMCM7`, `R-F64VS`, `R-48XTJ` (`INTERNALS.md`): Shared menu and
  dropdown controls behave consistently, no maintainer-confirmed decision is contradicted, and no harness or provider
  branch is added.
- `R-9GM3R`, `R-N1BTB`, `R-G9FHQ`, `R-714H9`, `R-ZGVYP`, `R-SDZ3R`, `R-W4PPP`, `R-HHRNV`, `R-DK175`, `R-KR9GC`,
  `R-FSJA7`, `R-2805S`, `R-REG31`, `R-9K1CK`, `R-Y35VV` (`CONTRACT/keyboard-focus.md`): Single menu highlight (with
  field-driven and picker-button lists exempt), early key ordering, submenu focus and hover rules, prompt setting menu
  scrolling, macOS Tab reach on pop-ups, focus trapping and return, after-close guards, and terminal key protection
  remain intact.
- `R-TB8SP` (`CONTRACT/session-view.md`): Split menus continue to follow shared keyboard rules including `Home`/`End`,
  pointer highlight without scrolling, and `Tab`/`Escape` close.
- `R-HGHZ2` (`CONTRACT/terminal-tabs.md`) and `R-CVYYR` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): The
  all-tabs list remains a group of tab buttons with separate Close buttons beside shell rows, and `End` focuses the last
  tab row rather than its Close button.
- `R-D5KC3`, `R-YPHS5` (`CONTRACT/launcher-composer.md`) and `R-FXEER`, `R-88QMK`, `R-1H5PE`
  (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`): Host picker keeps focus on its button, browses without
  committing, matches every host choice (including unavailable hosts), and preserves closed-control Enter behavior.
- `R-J71VR`, `R-XBPQ5`, `R-GTEKC`, `R-V4D20`, `R-895Y0`, `R-FZ5CF`, `R-4XB1H`, `R-8GH0R`, `R-QA2VK`, `R-HS3P1`,
  `R-VWZ6A`, `R-BKMZE`, `R-R3P45`, `R-AMSNJ`, `R-MGT79`, `R-RQADB`, `R-RW94D`
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`) and `R-TJPYT`, `R-SDZDW`, `R-7MSZ7`, `R-3R00D`, `R-RP3S2`
  (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`): All focus moves route through `focus.rs`, `focus::focus_in_layer`
  receives `.tab_stop(true)` handles, focus stays inside trapping layers, no bare printable keys are bound in text
  fields, held-key guards and reveal behavior remain intact, a layer's starting control is revealed by its own view, and
  only `focus::reveal_control` may be deferred to do it.
- `R-X7RG1`, `R-56JNK`, `R-PQ8Y1`, `R-RC5MA` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Escape priority,
  unentered submenu behavior, and pointer-moved highlight activation guard remain intact.
- `R-BHA03`, `R-3K9DF`, `R-2ZY9Q`, `R-4QMTF`, `R-8AQQD`, `R-PPBCM`, `R-FD7CR`, `R-YPT41`, `R-CEG08`, `R-7SK9F`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Host-supplied option labels match via `accessible_text()` and
  render escaped without saving escaped spellings, prompt setting menus keep `Home`/`End` scrolling, choice-control
  Enter rules stay unchanged, and type-ahead uses `ticker::wall_now` instead of reading the system clock directly.

### Must change

Routine feature and module spec additions and updates that follow directly from the settled behavior (none meets
`.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Placeholder IDs (`R-NEW-MENU-HOME-END`,
`R-NEW-SELECT-TYPEAHEAD`, `R-NEW-TYPEAHEAD`) are minted with `scripts/spec-for new-id` when the owning PR edits each
spec file.

1. **`R-NEW-MENU-HOME-END` (`CONTRACT/keyboard-focus.md`, `**Menus**` section, after `R-9GM3R`)** — added in PR 1
   (_follows directly from settled behavior_):
   - Current text: no current rule (previously referenced only indirectly in `CONTRACT/session-view.md`, `R-TB8SP`).
   - Proposed summary:
     `R-NEW-MENU-HOME-END: In a menu or dropdown list that holds keyboard focus, Up and Down move between choices, and unmodified Home and End jump to the first and last choice, skipping dropdown options that can't be chosen. In a prompt setting menu Home and End scroll instead (R-4QMTF). Lists whose field or button keeps focus follow their own rules (R-9GM3R, R-D5KC3).`
   - Proposed detail:
     `Modified Home or End leaves focus alone, and the destination scrolls into view. In the all-tabs list Up and Down also stop at the close buttons, but Home and End go to the first and last tab's row (R-HGHZ2).`
   - `enforced_by`: concrete `test:<path>::<name>` entries for the tests added/updated in PR 1 in
     `crates/gui/farhelm-gui/src/components/tests/menu_keys.rs`, `crates/gui/farhelm-gui/src/focus_tests.rs`,
     `crates/gui/farhelm-gui/src/hosts/menu/tests.rs`, `crates/gui/farhelm-gui/src/terminal/set/tests.rs`, and
     `crates/gui/farhelm-gui/src/components/tests/select.rs`.
2. **`R-NEW-SELECT-TYPEAHEAD` (`CONTRACT/keyboard-focus.md`, `**Menus**` section, after `R-NEW-MENU-HOME-END`)** — added
   in PR 2 (_follows directly from settled behavior_):
   - Current text: no current rule.
   - Proposed summary:
     `R-NEW-SELECT-TYPEAHEAD: Typing on a choice dropdown (not the launcher's Host picker, R-D5KC3), open or closed, moves its highlight to the first available option starting with the typed text, ignoring case, and changes nothing until Enter or Space. Space is never part of the typed text: it opens a closed dropdown and chooses in an open one. Typing restarts after a one-second pause, and a repeated letter cycles when no option starts with the longer prefix.`
   - Proposed detail:
     `Typing on a closed dropdown opens it on the match, or on its usual starting option when nothing matches. Escape closes it unchanged. Unavailable options are skipped. The launcher's folder and model lists are text fields and are not covered.`
   - `enforced_by`: concrete `test:<path>::<name>` entries for the tests added in PR 2 in
     `crates/gui/farhelm-gui/src/components/typeahead.rs` and `crates/gui/farhelm-gui/src/components/tests/select.rs`.
3. **`R-NEW-TYPEAHEAD` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`, `**The component layer**` section)** —
   added in PR 2 (_follows directly from settled behavior_):
   - Current text: no current rule.
   - Proposed summary:
     ``R-NEW-TYPEAHEAD: Choice dropdowns (`Select`) and the launcher's host picker use one type-ahead matcher (`components::Typeahead`), so typed text finds an option by the same rules in both; each caller decides which of its options can match and whether anything besides the pause restarts the typed text (R-NEW-SELECT-TYPEAHEAD, R-VEBV5).``
   - `enforced_by`: concrete `test:<path>::<name>` entries for the tests in
     `crates/gui/farhelm-gui/src/components/typeahead.rs` (including the `İ` repeat-cycling case),
     `crates/gui/farhelm-gui/src/components/tests/select.rs`,
     `crates/gui/farhelm-gui/src/launcher/view_tests.rs::typeahead_finds_a_host_and_escape_cancels`, the new host picker
     prefix/cycling tests in `crates/gui/farhelm-gui/src/launcher/view_tests.rs`, and `review`.
4. **`R-VEBV5` (`crates/gui/farhelm-gui/src/launcher/INTERNALS.md`, `**Host picker**` section)** — updated in PR 2
   (_follows directly from settled behavior_):
   - Current summary:
     `R-VEBV5: Host picker typeahead matches a case-insensitive name prefix, restarts after a one-second pause and cycles on a repeated letter.`
   - Current detail: `Beyond R-D5KC3 (typeahead finds a name), the prefix match, the one-second restart and cycling.`
   - Proposed summary:
     `R-VEBV5: Host picker typeahead matches a case-insensitive name prefix, restarts after a one-second pause and cycles on a repeated letter when no name starts with the longer prefix.`
   - Proposed detail:
     `Beyond R-D5KC3 (typeahead finds a name), the prefix match, the one-second restart and cycling when no name starts with the longer prefix. The matcher is shared with choice dropdowns (R-NEW-TYPEAHEAD).`
   - `enforced_by`: the new host picker doubled-prefix and cycling tests in
     `crates/gui/farhelm-gui/src/launcher/view_tests.rs`, plus `review`.
5. **`crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`implements_rules`)** — updated in PR 1 (_manifest honesty for the
   microphone menu in `voice/overlay.rs`_):
   - Current text: no pin for `R-NEW-MENU-HOME-END`.
   - Proposed change: add the minted ID of `R-NEW-MENU-HOME-END` to `implements_rules`.

### Concern checklist

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No — GUI-only keyboard handling; no helm–supervisor messages or stored launches
    change.
  - `R-6D400` (terminal and agent host wire): No — no terminal-host or agent-host wire frames, hello negotiation,
    adoption, or checkpoints change.
  - `R-RDJKN` (release site and web): No — nothing fetched from `get.farhelm.io` / `farhelm.io` or sent to feedback
    changes.
  - `R-ZM4W8` (persisted state): No — all state is in-memory UI focus and transient type-ahead prefix; no database
    schema, file format, state-directory layout, or persisted default changes.
  - `R-QMPWJ` (running sessions): No — no session launch/resume format or path changes.
  - `R-C5698` (installer and updater layout): No — no installer, updater, Mac bundle, or release-site layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`)**:
  1. Older/newer component wire, schema, or default compatibility: No.
  2. Surviving restart or running sessions after update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No — `layers::panel` applies only inside open
     menu layers, never in a terminal (`TERMINAL_CONTEXT`).
  5. Outbound connection, credential flow, trust decision, or destructive action: No — type-ahead only moves highlight
     without committing or firing `on_choose` until `Enter`/`Space`, `Home`/`End` only move menu focus without
     activating any destructive menu item, and in the all-tabs list `End` lands on the last tab row rather than its
     Close button (`CONTRACT/keyboard-focus.md` and `CONTRACT/terminal-tabs.md` opened and verified).
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No — shared menu and dropdown code has zero
     harness or provider branching.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations")**: No async UI operation is added
  or changed. Pressing `Home`, `End`, or typing characters in a menu or dropdown is an instant local in-memory focus
  move (opening a dropdown with `before_open` follows the existing synchronous popover open path with no new overlap
  window).

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up edits. Any rule change not
listed under `### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (`plans/.agents/executing.md`, "Executing one plan", step 10). Verified local text and spec corrections do not
restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
