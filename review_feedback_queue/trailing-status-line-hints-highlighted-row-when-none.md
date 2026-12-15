# Status line hints "Enter runs the highlighted row · Tab completes it" when the open slash menu has no highlighted row

Reviewed commit: 18532b0d7ea85b86a284742a49e16b393568ce0d

## TLDR

When a direct-agent session has nothing advertised in the status line and the open slash menu has no highlighted row
(for example, the agent withdrew the last matching command or dropped the sole advertised setting so the menu shows "No
matching command", or withdrew your arrow-picked row), the status line still says "Enter runs the highlighted row · Tab
completes it · Esc closes the menu". In that state there is no highlighted row, Tab moves focus out of the editor
instead of completing anything, and Enter sends or runs the typed draft instead of running a highlighted row.

## Details

Bucket: `other`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `status_line_element` checks `slash_shown_open().is_some()` without checking `highlighted.is_some()`

Reviewer record `slash-menu-origin-ui-and-tooling/f1` (finding, log line 8, revised in Turn 2 synthesis); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:5135-5149` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `18532b0d7ea85b86a284742a49e16b393568ce0d` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

At `crates/gui/farhelm-gui/src/direct_agent/view.rs:5140`, `status_line_element` decides whether to show
`SLASH_KEYS_TEXT` (`"Enter runs the highlighted row · Tab completes it · Esc closes the menu"`, `view.rs:499`) solely by
checking `self.slash_shown_open(window, cx).is_some()`.

`slash_shown_open` (`view.rs:3469-3474`) delegates to `slash_shown` (`view.rs:3441-3458`), which returns
`Some(Shown { draft, entries, highlighted: None })` in three situations:

1. The agent withdraws the last matching row (`entries.is_empty()`, rendering `EMPTY_TEXT` `"No matching command"` at
   `slash.rs:2040-2053`).
2. A `session/set_config_option` answer omits the only advertised setting (`#5641`, `16076b15`) while `/model ` or
   `/effort ` is open, simultaneously flipping `said` from `true` to `false` and emptying `entries` into
   `"No matching command"`.
3. The agent withdraws the user's arrow-picked row while other rows remain (`highlighted` is `None` at
   `view.rs:3447-3450`).

In all three states, `complete_slash` (`view.rs:3832-3834`) returns `false` on `shown.selected() == None`, so Tab moves
focus out of the editor instead of completing anything, and `submit` (`view.rs:2520-2645`) takes the `selected == None`
branch (falling through to `slash::typed` or refusing a withdrawn pick) rather than running a highlighted row. Only
Escape still closes the menu.

How to verify: attach a session with only `model` advertised, open `/model `, deliver
`SessionMetaUpdated(SessionMeta::default())` (as `#5641` can when a setting answer omits the option), and check
`STATUS_ID`'s label: it displays `SLASH_KEYS_TEXT` directly below an empty `"No matching command"` menu.

Fix: distinguish `shown.selected().is_some()` from an open menu with `highlighted.is_none()` (show `SLASH_KEYS_TEXT`
only when a row is highlighted, and show an accurate hint when open with no highlight — keeping `Esc closes the menu`,
never `Esc cancels the turn`, since Escape still closes the menu first).

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-origin-ui-and-tooling/f1` (finding), group `slash-menu-origin-ui-and-tooling`, findings log line 8
