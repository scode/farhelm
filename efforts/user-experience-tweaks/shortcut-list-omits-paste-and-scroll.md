# Keyboard shortcuts leaves out the terminal's paste, copy and scroll keys

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reading a long answer presses Page Up, which goes to the agent. They open Keyboard shortcuts and find a Terminal
section with tabs, text size and "Paste via file upload", but nothing about scrolling. The keys are Shift+Page Up and
Shift+Page Down, which are hard to guess on a laptop. On Linux, which has no Edit menu, the list also names no key for
ordinary paste, so the unusual upload variant looks like the only one. Nothing says that other terminal keys exist.

## Details

The Terminal group in `sections` (`crates/gui/farhelm-gui/src/shortcuts.rs:272-280`) has seven rows. The module
documentation says that Paste, Copy, Select All and the two paging keys are not listed. They are bound in
`TERMINAL_KEYS` (`crates/gui/farhelm-gui/src/actions.rs`, from line 1356): Shift+PageUp and Shift+PageDown on both
platforms, and Ctrl+Shift+V and Shift+Insert for paste on Linux. Linux has no copy key, because a finished selection is
copied by itself, which the dialog does not say either.

Fix: add rows for scrolling a page and for paste, and on Linux a line saying that selecting text copies it. A link to
the full list in the documentation would be the smaller step.

Suggested bucket: `other`. The mouse wheel scrolls, and the Mac's Edit menu shows copy and paste. Confidence: confirmed
from source.

Possible cover: R-8SP9C (`CONTRACT/desktop-chrome-and-ui.md`) says these keys "are not listed". It gives no reason and
does not call it accepted, so the fix changes that rule.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
