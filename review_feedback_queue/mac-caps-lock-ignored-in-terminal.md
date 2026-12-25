# On a Mac, Caps Lock has no effect in a terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, turning on Caps Lock and typing in an agent's terminal or a shell still gives small letters. The key works in
every other app, so it looks broken here. Someone typing an environment variable's name or an SQL keyword has to hold
Shift for each letter.

At a password prompt, which shows nothing, someone who enters capitals with Caps Lock sends the wrong password and gets
no hint of the reason.

## Details

Suggested bucket: `high`. A basic key does nothing in every terminal on a Mac. Holding Shift works.

Confidence: confirmed from source, not observed running.

- `parse_keystroke` (`vendor/gpui_platform_macos/src/events.rs:478`) rebuilds a key's text from its key code and passes
  on only Shift and Option. With Caps Lock on, the A key has the name `a` and the text `a`.

- The Caps Lock state is read only for modifier changes (`events.rs:141`). Nothing under `crates/gui` uses it.

- `map_key` (`crates/gui/farhelm-input-mapping/src/keys.rs`) finds no difference between name and text and sends the
  key. The terminal's listener then stops the event (`crates/gui/farhelm-gui/src/terminal/attached.rs:1399`), so the
  system's text input, which knows about Caps Lock, never sees it.

- With Shift held, or on a layout whose letters are not ASCII, the key goes to text input. On Linux the text already has
  Caps Lock applied and differs from the key's name, so it takes that route too.

Possible cover: none found.

Verify: turn on Caps Lock on a Mac and type in a shell tab, or test `parse_keystroke` with an event that carries the
Caps Lock flag.

Fix: apply Caps Lock when the text is built, which makes `map_key` leave the key to text input. The name must stay lower
case so that shortcuts still match. This is a change to the vendored code and needs its patch file. Consulting the
window's Caps Lock state in the terminal's listener would avoid that.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
