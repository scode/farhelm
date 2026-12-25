# A session's warnings appear only on its row, so a collapsed group, a filter or a long list hides them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm shows a red bell on a session's row when something is wrong with that session, for example when Restart will not
be able to resume its conversation, or when its containers may still be running. If the row is not in view, because its
group is collapsed, a filter leaves it out, or the list is scrolled, nothing else in the window mentions it. This is so
even while the user is working in that session: its header shows nothing. The user may learn of it only when Restart
fails to bring the conversation back.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The only code that reads a session's notifications is `crates/gui/farhelm-gui/src/notices_bell.rs` (:297, :538), and the
bell is drawn only as part of a row (`crates/gui/farhelm-gui/src/session_list.rs:1313`). The mark on a collapsed group
comes from its members' live status (`crates/gui/farhelm-gui/src/session_list/groups.rs:78-81`) and ignores
notifications. The open session's header has no bell, and the bell in the rail counts only notices about hosts and the
app.

To verify, search for readers of `info.notifications`, or collapse a group that holds a session with an unread
notification.

Fix: show the bell in the open session's header, and mark a collapsed group that holds an unread one.

Confidence: confirmed from source.

Suggested bucket: `other`. The warning is still on the row, and its consequence usually comes later.

Possible cover: R-ZD3HY and R-22CEA put the bell on the row and ask that it be "unmistakable when something is unread",
which supports this item. R-FVDZW keeps session bells separate from the rail's notices. None accepts that a hidden row
hides the warning.
