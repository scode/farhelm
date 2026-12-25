# Right-clicking a text field does nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user copies an access token or a host address from a web page, right-clicks the field in Farhelm to paste it, and
nothing appears. This is so in every field: Add host, passwords, a long first prompt, and the prompt editor of an agent
Farhelm draws itself. They have to know the keyboard shortcut or, on a Mac, use the Edit menu. Linux has no menu bar. In
a password field they may conclude that pasting is blocked.

## Details

Every kind of field is built with the toolkit's menu turned off
(`crates/gui/farhelm-gui/src/components/text_input.rs:598`, `:613`, `:629` and `:646`). The module documentation gives
one reason: the old app's release builds had no right-click menu on text. The toolkit's own menu cannot simply be turned
on, because its overlays are banned (R-BB5SS).

Fix: a small Cut, Copy, Paste and Select All menu drawn through Farhelm's layer manager, which already places a session
row's menu at the pointer (R-MRDFC). `EditCommand` in the same file already holds the actions.

Suggested bucket: `other`. The shortcuts and the Mac's Edit menu work. Confidence: confirmed from source.

Possible cover: R-B73XR (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says text fields have no context menu, with no
reason and no statement that this is accepted. R-SM9VF accepts only that Linux has no Select All shortcut. A Linux entry
in `TODO.md` about a Select All key mentions the missing menu in passing.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
