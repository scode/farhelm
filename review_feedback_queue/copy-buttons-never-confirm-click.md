# Several Copy buttons give no sign that they copied anything

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A host fails to connect. The user presses Copy next to "Last connection error" to paste the text into a chat. The button
looks the same afterwards. Other places in the app answer a copy: the folder and command in the bottom bar say "✓
Copied", and Settings says "Command copied". Having seen those, the user assumes that the click missed, presses again,
or pastes somewhere to check. A screen reader says nothing either. The same happens with Copy plan before setting up a
host, with Copy on the notice after an uninstall, and with Copy ID and Copy on an approval card.

## Details

`copy_button` (`crates/gui/farhelm-gui/src/components/copy_button.rs:32-39`) calls `copy_button_then` with an empty
callback. The module docs state the difference ("Copy plan leaves its label unchanged", line 6) without a reason beyond
the old app's behavior.

Callers, none of which confirms on its own: `hosts/setup.rs:1082` (Copy plan), `hosts.rs:1086` (last connection error),
`hosts/uninstall.rs:581` (kept data path, which the notice's line does not show, so the user cannot see what was copied
without hovering), `approvals/card.rs:391` (Copy ID) and `approvals/card.rs:471` (Copy). All are under
`crates/gui/farhelm-gui/src/`.

Controls that do confirm: `components/copy_field.rs` (`CopyFeedback`), the Tensorlake key command in Settings, and
copying a file's contents (R-NY7J3 in `CONTRACT/file-links.md`).

A fix gives `copy_button` the `CopyFeedback` state that the copy field already uses, so that the label reads "✓ Copied"
for the same time with its width reserved, and announces it as the field does.

Confidence: confirmed from source. Suggested bucket: `other`, because the copy itself works. Possible cover: R-3FK26
(`CONTRACT/terminal-links.md`) says that clipboard failures are silent, on purpose. It does not speak of a successful
copy.

This came from the whole-product user-experience review. It was read from source and not reproduced.
