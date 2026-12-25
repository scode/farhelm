# The Settings item in a host's menu does not match what the dialog holds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user wants to give an SSH host a GitHub token or a tunnel. Its menu says "Settings: Connection, appearance, and
permissions", so they look elsewhere, although the dialog has a section for each. Another user wants to rename a
sandbox. The menu promises "Name", but the dialog has no such field. It is called "Alias", on a page named "Connection".

## Details

`settings_words` (`crates/gui/farhelm-gui/src/hosts/menu.rs:65-80`) gives "Connection, appearance, and permissions" for
an SSH host and "Name, appearance, checkouts, and permissions" for the others. Its comment says that Name refers to the
Alias field in Connection. The dialog's sections are Connection, Appearance, Checkouts, Permissions, Credentials and
Tunnels (`crates/gui/farhelm-gui/src/hosts/settings.rs:704-713`), and the field's label is "Alias"
(`crates/gui/farhelm-gui/src/hosts/settings.rs:1889-1890`).

Fix: use one word for the name in both places, and name credentials and tunnels in the SSH host's description or help.

Bucket: `other`. The dialog is one click away and easy to look through.

Confidence: confirmed from source. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: none found for the menu's words.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
