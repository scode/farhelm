# New's search list shows a template's shortcut as a bare digit, which types into the search box

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who gave a template the shortcut Cmd+1 (Ctrl+Shift+1 on Linux) opens New and sees the template's row with a key
cap reading only "1", beside caps for the arrow and Return keys that do work as printed. The keyboard is in the search
box, so pressing 1 types a 1 and replaces the list with search results. The template list opened with Cmd+J shows the
full shortcut for the same template.

## Details

`crates/gui/farhelm-gui/src/launcher/view/search/start.rs:814-816` draws `key_chip(key, ...)` with the raw stored digit.
The quick switcher and the Cmd+J list pass the same value through `templates::number_key_name`
(`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1454-1457`,
`crates/gui/farhelm-gui/src/templates.rs:178-184`). The launcher row's hover help and accessible name mention neither
the shortcut nor the quick-launch mark.

Fix: use `number_key_name` in the launcher's row too, and put the shortcut in the row's accessible name. The Templates
dialog's own key button shows a bare digit on Linux on purpose, because it is the control that assigns the digit; it is
not part of this.

Verify: with a template on key 1, open New and compare its row with the row in the Cmd+J list.

Confidence: confirmed from source, not run. Suggested bucket: other, because the user finds out at once and loses
nothing. Possible cover: none found. R-KJ5VF asks that the same operation is presented alike, which supports the fix.

Source: the whole-product user-experience review of the commit above; source analysis only.
