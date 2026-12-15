# Hiding the slash menu for lack of room schedules no redraw, leaving menu key hints and moved-default notes stuck on screen

Reviewed commit: 18532b0d7ea85b86a284742a49e16b393568ce0d

## TLDR

When an open slash menu hides because there is no longer enough vertical room above the editor (from shrinking the
window or a tall permission request raising the ask bar), Farhelm schedules no follow-up redraw. In an idle session,
both the status line ("Enter runs the highlighted row · Tab completes it · Esc closes the menu") and any moved-default
refusal note ("That command is no longer shown. Choose again.") stay stuck on screen indefinitely while no menu is drawn
and Enter/Tab act directly on the editor.

## Details

Bucket: `other`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Deduplicated from two reviewer records sharing the same `PlacedPopover` hidden-transition missing-redraw root cause:

- `slash-menu-origin-ui-and-tooling/f2` (finding, log line 3; reviewed commit
  `18532b0d7ea85b86a284742a49e16b393568ce0d`, `view.rs:5135-5149`) — stuck status-line key hints (`SLASH_KEYS_TEXT`,
  `R-P8XKC`).
- `slash-menu-guards-and-focus/f4` (finding, log line 11; reviewed commit `be559b23ce2db9697f3173bcf076ab71dee87814`,
  `view.rs:5827-5857`) — stuck moved-default `"Choose again"` refusal note (`PICK_GONE_TEXT`, `R-51AQN`).

- Reviewed commits: `18532b0d7ea85b86a284742a49e16b393568ce0d` (#5640) and `be559b23ce2db9697f3173bcf076ab71dee87814`
  (#5614) (still present at `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Both `status_line_element` (`view.rs:5136-5149`) and the moved-default retirement block in `Render for DirectAgentView`
(`view.rs:5827-5857`) test whether the slash menu is drawn by calling `self.slash_shown_open(window, cx)`, which reads
`self.slash.lacks_room(window)` -> `Anchor::lacks_room_above(window)` (`layers.rs:737-742`).

On frame N where the anchor moves up so `room_above < MENU_MIN_ROOM` (either from a window resize or from a
`PermissionRequested` ask bar arriving):

1. `DirectAgentView::render` runs before `Anchor::track()`'s prepaint updates `anchor.bounds` and before
   `PlacedPopover::prepaint` (`layers.rs:2946-2952`) hides the popover. Therefore both `status_line_element` and the
   moved-default check see frame N-1's `lacks_room() == false`, drawing `SLASH_KEYS_TEXT` and keeping `PICK_GONE_TEXT`.
2. `PlacedPopover::prepaint` then reads frame N's updated bounds, sets `self.hidden = true`, returns early without
   drawing `SlashMenu` (so `SlashMenu::recorder` never runs), and schedules no follow-up redraw of `DirectAgentView`.
3. In `view.rs:5892-5908`, `measure`'s deferred `fit_composer` (`view.rs:4990-5017`) calls `cx.notify()` only when
   `composer.room_for_menu` changes (at `height >= ASK_CONTROLS`), which does not change on an ask-bar arrival or a
   resize that stays on one side of `ASK_CONTROLS`.

In an idle session (no per-second turn timer), no follow-up frame is drawn until unrelated input or agent output
arrives, leaving `SLASH_KEYS_TEXT` and `PICK_GONE_TEXT` contradicting the hidden menu indefinitely, in violation of
`R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-51AQN`
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`). Enter itself reads live `lacks_room` and acts on the hidden
state, so there is no data-loss or security consequence.

The test `the_status_line_names_the_menus_keys_while_the_menu_is_open` (`tests.rs:6396-6457`) masks this by calling
`test_support::redraw(h.cx)` after `h.resize(...)` (and `test_support::label` forces a refresh).

How to verify: in an idle session with `/` open (or starting from `h.enter_on_a_default_swapped_unseen()`), shrink the
pane below `MENU_MIN_ROOM` or push a tall `PermissionRequested`, settle scheduled work without calling an extra `redraw`
/ `window.refresh()`, and inspect `window.driver_nodes()` / `last_label`: `MENU_ID` is absent while `STATUS_ID` still
displays `SLASH_KEYS_TEXT` and `CLEAR_REFUSAL_ID` still displays `PICK_GONE_TEXT`.

Fix: schedule a follow-up redraw when `PlacedPopover::prepaint` flips `self.hidden` (e.g., via
`window.defer(cx, |window, _| window.refresh())` matching `ScrollRegion::prepaint` at `focus.rs:1366`), or compare
`self.slash.lacks_room(window)` in `DirectAgentView`'s post-prepaint `measure` deferral against the value used during
`render` when `self.slash.opened()` is true and call `cx.notify()` if it flipped.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-origin-ui-and-tooling/f2` (finding), group `slash-menu-origin-ui-and-tooling`, findings log line 3
- `slash-menu-guards-and-focus/f4` (finding), group `slash-menu-guards-and-focus`, findings log line 11
