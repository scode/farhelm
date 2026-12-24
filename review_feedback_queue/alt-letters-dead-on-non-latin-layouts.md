# On Linux with a Cyrillic or Greek layout active, Alt+letter does nothing in a terminal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A Linux user whose keyboard is switched to Russian, Greek or another non-Latin layout presses Alt+B (back one word) or
any other Alt+letter in a terminal, and nothing happens. Alt with an accented letter key (Alt+é, Alt+ä) is dropped the
same way.

## Details

Bucket: `high`. Every Alt+letter shortcut is dead for people who work on such a layout, a moderate and constant problem
for them. Uncertain: nothing wrong is sent and switching layout works around it, so `other`, the reviewer's suggestion,
is arguable.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The module docs (`crates/gui/farhelm-gui/src/terminal/attached.rs:209-211`) say that a key
left to text input with Alt held 'types nothing there' and 'the gap is recorded, not built around'. That is a code
comment, and it does not mention losing every Alt shortcut. R-PT2FR's complete list has no Alt entry.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:170`

Route, by source: Linux, Cyrillic layout, Alt plus the key a US layout calls B, in a focused live terminal.

- `vendor/gpui_platform_linux/src/linux/platform.rs:1574-1617`: the key's text is not ASCII, so the label comes from
  `guess_ascii` (1430-1481) and is "b". `key_char` is the Cyrillic letter. Alt stays set.
- `crates/gui/farhelm-input-mapping/src/keys.rs:170-174`: a non-ASCII `key_char` that differs from the label selects
  text input unless Ctrl or Cmd is held. Alt is not excluded, so `map_key` returns Text { cancel: false } before
  `client_action` runs.
- `attached.rs:2111-2160` turns that into TextInput and lets the key propagate. Linux text input accepts a key only when
  its modifiers are a subset of Shift (`wayland/window.rs`, `handle_input`, 1612-1635; `x11/window.rs`, `handle_input`,
  1218-1243). With Alt held the character is discarded.

Ctrl+letter works, because the rule excludes Ctrl and the label "c" gives keyCode 67.

The ported policy would send the Alt chord: `client_action`'s non-Mac Alt arm accepts keyCodes 65-90, and the supervisor
encodes keyCode 66 with Alt as ESC b (`crates/farhelm-supervisor/src/grid_input.rs:521-528`; `grid-keys.jsonl:409`).

For é, ä and similar keys outside `guess_ascii`'s table, `infer()` finds no ASCII label and the result is the same drop.

Rule: R-CAP7W says what works over plain SSH must work here, within R-PT2FR, whose list "is the whole set of accepted
divergences" and has no Alt entry.

Tests: `option_altgr_dead_keys_and_preferred_character_use_commit_path` covers a differing `key_char` without Alt on
Linux and with Option on Mac. `native_projection` models a US layout only.

Verify: `map_key` on `Platform::Linux` with key "b", `key_char` Some("и") and alt set returns Text instead of Send with
kc 66.

Fix: on Linux, exclude Alt from the rule at `keys.rs:170-174` when the label is ASCII, so the chord goes to
`client_action`. A non-ASCII label with Alt needs ESC plus the character sent as text. Whether any layout reports its
third level with the Alt bit set should be checked first.

Confidence: likely; the path is confirmed by reading and was not run. Unverified premise: xkb reports the plain letter
as the key's text while Alt is held, which holds on layouts where Alt selects no level.

Possible cover: the terminal module docs (`crates/gui/farhelm-gui/src/terminal/attached.rs:209-211`) say a key left to
text input with Alt held "types nothing there" and "the gap is recorded, not built around". That is a code comment, not
a rule, and it does not mention non-Latin layouts losing every Alt shortcut.
