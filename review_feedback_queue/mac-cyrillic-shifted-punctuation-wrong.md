# On a Mac with a Russian keyboard layout, Shift with a number key types the wrong character

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone typing Russian on a Mac gets the wrong character in a terminal when they hold Shift with a number key. On
Apple's Russian layout Shift+7 is the full stop, but the terminal receives &. The letters come out right, so sentences
written to an agent end in symbols.

The same keys work in other apps. In Farhelm the person has to switch layouts for the punctuation or paste it. Other
layouts with non-Latin letters are affected wherever their shifted characters differ from the US ones.

## Details

Suggested bucket: `high`. It breaks ordinary punctuation in every terminal for these users.

Confidence: confirmed from source for Shift+7. The vendored code's own comment gives that case. Which other keys and
layouts are affected rests on general knowledge of the layouts.

- For a layout whose letters are not ASCII, `vendor/gpui_platform_macos/src/events.rs:457` names keys by the layout used
  with Cmd. The comment above it says: 'Russian 7 | 7 | cmd-7 | cmd-& (shift-7 is . but when cmd is down, should use cmd
  layout)'. Shift+7 arrives with the name `&` and the text `.`.

- `map_key` (`crates/gui/farhelm-input-mapping/src/keys.rs:123`) restores the Shift that was really held. The tests from
  line 163 on then look for a reason to use the text instead of the name. One needs text that is not ASCII. The last one
  compares the text with the name, but only when Shift is not held. A shifted ASCII character passes neither, so the key
  is sent under its name.

- `other_key` (`crates/farhelm-supervisor/src/grid_input.rs`) types the name of a one-character key as it is.

- The macOS code offers the key to the app before the system's text input, because this layout is not an input method
  (`vendor/gpui_platform_macos/src/window.rs`, `handle_key_event`).

Possible cover: none found. The queue items about Alt with letters on non-Latin layouts, Alt with symbols on Linux and
ASCII dead keys on a Mac concern other keys. Their fixes touch the same function.

Verify: a `map_key` test with key `&`, text `.`, native Shift and `Platform::Mac` should return text input.

Fix: without Ctrl, Option or Cmd, use the text whenever it differs from the key's name, with or without Shift. Keep the
existing handling where the two differ only in letter case.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
