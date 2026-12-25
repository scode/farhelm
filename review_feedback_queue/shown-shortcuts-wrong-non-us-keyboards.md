# On non-US keyboards several shown shortcuts do something else or cannot be typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a German Mac keyboard reads "Larger terminal text" with Cmd, Shift and + in the button's help or in Keyboard
shortcuts. They press the key marked +, and Farhelm switches to the next terminal tab. The brackets shown for switching
tabs need Option on that keyboard, and Farhelm refuses any chord with Option. The key shown for Keyboard shortcuts, Cmd
and /, does nothing when typed as printed. On Linux the shown chord for Keyboard shortcuts is the chord of numbered
template 7, so it can start an agent session, and the chord shown for smaller text opens the shortcut list. Nothing in
the app says that these are US key positions.

## Details

`PHYSICAL_KEYS` (`crates/gui/farhelm-gui/src/actions.rs:1672`) ties Keyboard shortcuts, the text size steps, the tab
steps and the number keys to key positions, and `physical_on` (line 1717) requires exactly the listed modifiers and
refuses Option. `typed_in` never falls back to the printed character on real hardware. The labels are fixed US
characters: `crates/gui/farhelm-gui/src/shortcuts.rs:219` and `:275-278`, and the hover help in
`crates/gui/farhelm-gui/src/terminal/text_size.rs:248` and `:262`. The user documentation prints the same characters and
explains positions only for the number keys.

On the standard German layout + sits at the US ] position, - at the US / position, and / is Shift+7. That gives the
results above: on a Mac, Cmd+Shift with + matches the next-tab row and Cmd+Shift+7 matches nothing, because the number
rows take Cmd alone. On Linux every row takes Ctrl+Shift, so Ctrl+Shift+7 is the number 7 row and Ctrl+Shift with - is
the Keyboard shortcuts row.

Verify: read the table beside a German layout chart, or switch the system layout and press the shown keys.

Fix: show the character the current layout prints at that position. Alternatives are to accept the printed character for
the punctuation rows as well, or at least to say in the dialog that the keys are US positions.

Suggested bucket: `high`. The app's own help names the wrong key for everyone on such a layout. The on-screen buttons
and tabs still work, which argues for `other`. Confidence: confirmed from source for the matching and the labels; the
layout positions are the standard German ones, and nothing was observed running.

Possible cover: R-NV6YA, R-B0PDJ, R-T9ZRX, R-1SFYJ and R-XQ00Q specify matching by position. None accepts showing a
character that is not on that key. R-1W0T8 (`CONTRACT/desktop-chrome-and-ui.md`) says each shortcut is shown in the form
this client handles. `alt-symbols-wrong-on-non-us-layouts.md`, `alt-letters-dead-on-non-latin-layouts.md` and
`mac-ascii-dead-keys-sent-uncomposed.md`, which the plan `keyboards-type-their-letters` fixed, were about what a
terminal program receives.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
