# On a Mac, holding a capital or non-Latin letter in a terminal likely does not repeat it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, holding a small letter in a terminal repeats it, which people use to move around in vim or a pager. Holding a
capital, such as Shift+N to step back through matches, likely acts once and then stops, or opens the macOS menu of
accented letters. On a Russian or other non-Latin layout this applies to every letter.

Nothing explains why some letters repeat and others do not. Pressing the key again and again works.

## Details

Suggested bucket: `other`. There is an easy way around it and nothing is lost.

Confidence: likely. That the held key is handed to macOS is confirmed from source. What macOS then does was not
observed.

- `client_action` (`crates/gui/farhelm-input-mapping/src/keys.rs:489`, `capital`) leaves a capital letter to text input.
  `map_key` does the same for text that is not ASCII. A small Latin letter is sent as a key, and so are its repeats.

- For a held key the app did not take, `handle_key_event` (`vendor/gpui_platform_macos/src/window.rs:3116`) types the
  character itself only if the input handler turns the press-and-hold feature off. Otherwise the event goes to AppKit.

- `apple_press_and_hold_enabled` defaults to true (`vendor/gpui/src/platform.rs:2753`) and nothing overrides it. A
  search of the crates and the packaging found no `ApplePressAndHoldEnabled` setting.

- The terminal's module docs (`crates/gui/farhelm-gui/src/terminal/attached.rs`, "Input") say 'Held keys repeat to the
  program, as in any terminal'.

Possible cover: none found.

Verify: on a Mac, hold Shift+J in vim in a Farhelm terminal, and hold a letter with a Russian layout.

Fix: answer false for the terminal. The method belongs to `InputHandler`, and the `ElementInputHandler` that wraps the
terminal's handler does not forward it, so this needs a small vendored patch or an input handler of the terminal's own.
Text fields should keep the accent menu.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
