# The Rename shortcut does nothing, without a message, while the session is held

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user restarts the open session on a slow host and, while it works, presses Cmd+L (Ctrl+Shift+L on Linux) to rename
it. No dialog opens and nothing is said. The same silence meets the shortcut for as long as a question about that
session waits for an answer, possibly on a row that is out of view, and for as long as its sandbox stays in the "Delete
failed" state. The user cannot tell a refused shortcut from one that is broken or was typed wrongly.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`open_for_selected` (`crates/gui/farhelm-gui/src/session_list/rename.rs:295`) calls `open_returning` (:153) and ignores
what it returns. `open_returning` gives up when `menu::refused` is true (:161-162) or the session is a retired container
session (:169), and leaves only a debug log line. `menu::refused`
(`crates/gui/farhelm-gui/src/session_list/menu.rs:825-831`) covers a request in flight, open questions about the
session, and an environment that is changing or being deleted, a failed deletion included.

To verify, press the shortcut in the rename tests while an operation is in flight on the open session, and look for any
visible change.

Fix: show the reason briefly where the user is looking, for instance on the open session's header, or open the editor
and refuse only the save.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is lost, and most of these states are brief.

Possible cover: R-JV4T2 specifies the shortcut and says nothing about a refusal. `menu-items-greyed-without-reason.md`
records the matching gap in the session's menu. It uses the same hold but different code.
