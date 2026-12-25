# The Linux app has no keyboard shortcut for New session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Mac users press Cmd+N to start a session. A Linux user tries Ctrl+Shift+N, the counterpart of Farhelm's other Linux
shortcuts, and New does not open. Keyboard shortcuts lists Quick switcher, Delete, Rename and itself, and simply has no
row for New. A keyboard way exists: open the quick switcher, type a name and choose "New session named". Neither the
list nor the New button mentions it.

## Details

`NEW_SESSION_MAC` (`crates/gui/farhelm-gui/src/actions.rs:293`) is the only binding, and the row in `TERMINAL_KEYS`
(about line 1320) has no Linux chord. `sections` (`crates/gui/farhelm-gui/src/shortcuts.rs:210`) adds the New row on a
Mac only, and the New button's help (`crates/gui/farhelm-gui/src/launcher/entry.rs:68`) drops the shortcut on Linux. No
other binding uses Ctrl+Shift+N. The quick switcher offers its New row only once something is typed
(`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs`).

Fix: bind a Linux chord such as Ctrl+Shift+N and list it. At the least, mention the quick switcher.

Suggested bucket: `other`. The button works, and the Linux desktop app is not offered to users yet. Confidence:
confirmed from source.

Possible cover: R-8CDKF and R-YHJA3 (`CONTRACT/desktop-chrome-and-ui.md`) state that the Linux app has no New shortcut.
Neither gives a reason or calls it accepted.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
