# Sessions can be marked only with a mouse

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a host reboots, a keyboard user has fifteen interrupted sessions. With a mouse they could mark them all and
restart them together. From the keyboard there is no way to mark even one: Enter or Space on a row opens the session,
and the row's menu has no Mark command. They have to restart each session separately. The same holds for stopping,
deleting, muting and moving several sessions.

## Details

Suggested bucket: `high`. A whole feature, including bulk recovery after a reboot, is unavailable to keyboard and screen
reader users. `other` is arguable, since each session can still be handled singly. Confirmed from source by looking for
every caller that marks a row.

Paths are under `crates/gui/farhelm-gui/src/` unless they say otherwise, with line numbers from the reviewed commit.

A row decides between opening and marking from the click's modifier keys (`session_list/row.rs:531`,
`session_list/marking.rs:98-112`). A click made with Enter or Space always carries no modifiers
(`vendor/gpui/src/interactive.rs:359-362`), so it always opens, and the comment there says so. The only other production
route is the Shift+drag sweep (`session_list.rs:981`, `session_list/pin_drag.rs:1492`).

Once something is marked, the controls of the marked-sessions bar can be reached by keyboard. Only the entry is missing.
A screen reader is also not told that a row is marked: the docs of `session_list/row.rs` say that nothing about the mark
reaches assistive technology.

Possible cover: R-M35J3, R-AE8SZ and R-XMZWD (`CONTRACT/session-list.md`) name the mouse gestures. None says that
keyboard marking is left out on purpose. R-R42A3's list of known keyboard gaps does not name it.

Verify by reading the callers of the marking functions, or by trying Enter, Space and Shift+F10 on a focused row. Fix:
add Mark and Unmark to a row's menu, or a key on a focused row with Shift and the arrows for a range, and expose the
marked state on the row.

On 2026-12-24 the maintainer answered the triage question "Should everything work with only the keyboard, and be read
out by a screen reader?" with "Fix them all" for 20 other recorded findings. This one was not among them.

This comes from the whole-product user-experience review at the reviewed commit. It was read from source and not run.
The defect was still on main on 2026-12-24.
