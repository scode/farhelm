# The template list shows shortcut keys that do nothing while the list is open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Cmd+J (Ctrl+Shift+J on Linux) to see which shortcut a template has. The list says "⚡ quick launch ⌘P"
and "number keys ⌘1 … ⌘0", and the row they want shows ⌘3. They press ⌘3. Nothing starts and nothing is said. They have
to press Enter on the row, or close the list and press ⌘3 again. Looking up the key and then pressing it is the natural
use of this list. The quick switcher's Quick launch row shows its shortcut in the same way, and it is ignored there too.

## Details

`header_hints` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1296-1352`) draws the hints and the rows draw
their keys (`:1454-1457`). Only the main view handles the two actions
(`crates/gui/farhelm-gui/src/main_view.rs:413-416`), and `on_page`
(`crates/gui/farhelm-gui/src/templates/dispatch.rs:400`) refuses while a dialog other than New holds the keyboard. The
press is consumed without effect.

Fix: in this list, let the quick-launch and number shortcuts close it and launch, as picking the row does. Otherwise
word the hint so that it is clear the keys work once the list is closed. Verify by pressing a shown shortcut in the open
list.

Confidence: confirmed from source, not run. Suggested bucket: other; Enter or a click works. Possible cover: R-42F0M
specifies the hints, and R-SNQ66 and R-DBRVK that other visible dialogs keep the keyboard. Neither notes that the list
advertises keys it ignores.

Source: the whole-product user-experience review of the commit above; source analysis only.
