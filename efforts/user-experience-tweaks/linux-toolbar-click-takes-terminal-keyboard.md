# On Linux, clicking the text size or a copy field takes the keyboard from the terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the Linux app, a user writing a prompt clicks the + button to make the text bigger and goes on typing. The letters go
nowhere, and each space makes the text bigger again. The same happens after clicking the folder or command in the bottom
bar to copy it, where a space or Enter copies it again. The user has to click the terminal and type the lost words
again.

## Details

Bucket: `other`. The cost is some lost typing and a click, and there is no released Linux build of the app yet
(`docs/install_uninstall.md`).

On Linux a left press focuses the control under it (`CLICK_FOCUSES_CONTROLS`, `crates/gui/farhelm-gui/src/focus.rs:142`,
used at about 1237-1255). The text size buttons (`crates/gui/farhelm-gui/src/terminal/text_size.rs:244` and `258`) and
the copy fields (`crates/gui/farhelm-gui/src/components/copy_field.rs:255`) are ordinary controls, so they take the
focus and keep it. Enter and Space activate whatever has it (`crates/gui/farhelm-gui/src/components/mod.rs:475-502`). A
test in `session_pane/header_tests.rs` (about line 4297) guards against a size press taking the terminal's focus, but
only under the Mac's click rule.

R-QTNR6 (`CONTRACT/keyboard-focus.md`) says that the terminal doesn't take focus back from a control that holds it, and
its reason is the session filter. It doesn't discuss controls that act on the terminal and open nothing.

A fix: `Button::keeps_focus_on_press` (`crates/gui/farhelm-gui/src/components/button.rs:679`) already exists for the
Linux title bar. Use it for the size buttons, and give copy fields the same option. Run the existing test under the
Linux rule too, with `set_click_focuses_controls`. Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.
