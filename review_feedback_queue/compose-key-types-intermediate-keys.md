# On Linux, typing an accented letter with the Compose key also types the keys used to make it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Linux desktop where the app handles composition itself, a user who types an accented or special character with the
Compose key gets extra characters in the agent or shell. The keys typed on the way to the character reach the program,
and then the character arrives as well.

## Details

Bucket: `high`. Every multi-key Compose sequence corrupts what the user types on the affected desktops, though visibly
and without losing anything. It was read, not observed running.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-PT2FR's list 'is the whole set of accepted divergences' and has no entry for
composition. The `TODO.md` entry 'Input-method typing in grid terminals' is about drawing an input method's composition,
not about leaked keys.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:151`

Route, by source: Compose (keysym `Multi_key`), then apostrophe, then e, in a focused live terminal.

- How a half-finished sequence is reported: `vendor/gpui_platform_linux/src/linux/wayland/client.rs:2219-2268` feeds
  each non-modifier keysym to the compose state. On Composing it sets `keystroke.key_char` = None, calls
  SetMarkedText(`compose.utf8()` or the underlying dead key, else "") and still delivers a KeyDown with the key label
  intact. X11 does the same at `vendor/gpui_platform_linux/src/linux/x11/client.rs:1174-1235`. Nothing in the KeyDown
  says a sequence is in progress; `key_char` None is the only trace.
- The marked text is empty for `Multi_key` and for a plain intermediate key. The libxkbcommon header
  (`xkbcommon-compose.h`, `xkb_compose_state_get_utf8`) documents: "If the sequence is not complete, or does not have a
  viable result string, returns 0". xkbcommon-0.8.0 `src/xkb/compose.rs:163-171` turns 0 into None.
  `keystroke_underlying_dead_key` (`vendor/gpui_platform_linux/src/linux/platform.rs:1629`) returns text only for dead_*
  keysyms.
- The empty text reaches the terminal through `handle_ime` (`wayland/window.rs:1495-1520`) or `handle_ime_preedit`
  (`x11/window.rs:1259-1271`). `crates/gui/farhelm-gui/src/terminal/attached.rs:4515-4517`: `mark_text`("") records no
  composition, so `Composition::marked` is false.
- The apostrophe KeyDown has key "'" and `key_char` None. `attached.rs:2111-2136` calls `map_key`. The guards at
  `keys.rs:125` (marked) and `keys.rs:147` (dead) do not apply. `infer()` gives a keyCode. Every `key_char` fallback at
  `keys.rs:164-186` uses `is_some_and`, so a missing `key_char` never selects text input. `client_action` returns Send
  for an unmodified printable key (`keys.rs:461-469`), and the apostrophe goes to the program at
  `attached.rs:1389-1394`.
- The final key is Composed with key "eacute" and `key_char` "é". `infer()` returns None for the multi-character name,
  so é is committed as text. The program has received ' and é.

Lowercase letters, digits and symbols used as intermediate keys all leak. Capitals do not. Dead keys with a visible
underlying character are safe, because their marked text is non-empty and is set before the KeyDown. Dead keys the table
maps to None (`dead_greek`, `dead_currency`) mark nothing themselves; their own label starts with dead_, so they leak
nothing, but a plain intermediate key after one would.

Rule: R-CAP7W (`CONTRACT/terminal-core.md`) says what works over plain SSH must work here, within R-PT2FR, whose list
"is the whole set of accepted divergences" and has no composition entry. The module docs accept only that composition is
not drawn and where the candidate window sits (`attached.rs:213-217`).

Tests: none covers a printable key with `key_char` None during a compose sequence.
`program_input_routes_keys_to_the_program_or_text_input` builds its events without `key_char` or native identity and
expects Send.

Verify: `map_key` with native Some(Xkb("AC11"), shift false), key "'", `key_char` None, no modifiers and a default
Composition returns Send. Or type Compose ' e into cat on X11 without an input method.

Fix: treat a real event (native identity present) with a printable label, `key_char` None and no Ctrl, Alt or Cmd as
composing and leave it to text input. Alternatively have the platform layer flag Composing key downs. Add a test for the
sequence.

Unproven:

1. Never observed running.
2. Which desktops deliver the raw keys. If an input method composes on the app's behalf (through XIM or Wayland text
   input), this code never sees the sequence. How many users that spares was not established.
3. That a compose table is loaded. `get_xkb_compose_state` (`platform.rs:1322-1341`) consults `LC_CTYPE` and then "C",
   not LANG or `LC_ALL`. If no table loads, the Compose key composes nothing and the plain keys are ordinary typing,
   which is a different failure.
4. The header read is the one installed on the reviewer's machine; the library version a user runs was not checked.

Confidence: likely. The code path is confirmed by reading; points 1 to 3 above are not.
