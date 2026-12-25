# Rename, Mark read, Pin, Mute and Move to group go grey in a session's menu without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session's menu greys out Rename, Mark read, Pin, Mute and Move to group whenever Farhelm is holding the session for
something else. The greyed items keep their everyday descriptions, such as "Give this session a new title", so the user
cannot tell why they are unavailable or what would free them. Clone, Stop and Delete in the same menu do explain it.

Some of these holds last. A sandbox that failed to delete holds its sessions until someone retries in Hosts, and an
unanswered question about the session holds it until it is answered, even when that question is in another part of the
window. If such a session is muted, its bell still reads "Unmute" but clicking it does nothing.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`refused` (`crates/gui/farhelm-gui/src/session_list/menu.rs:825-831`) is the menu's `busy` flag. It is true for a
request in flight, a launcher wake, an open YOLO question on the row, an open question on the session's card, and
`environment::held` (`crates/gui/farhelm-gui/src/session_list/environment.rs:396-404`), which is true for every changing
state and for every `Deleting` state, a failed one included.

The affected items use `.disabled(busy)` and nothing else: `crates/gui/farhelm-gui/src/session_list/menu.rs:1058`
(Rename), :1077 (Mark read and Mark unread), :1302, :1320, :1383 (Mute);
`crates/gui/farhelm-gui/src/session_list/pins.rs:310` and :364; `crates/gui/farhelm-gui/src/session_list/groups.rs:409`.
The lifecycle items take their help from `offer.reason()` (menu.rs:1097, :1127). The bell builds help ending in "Unmute"
(`crates/gui/farhelm-gui/src/session_list/mute.rs:155`) and then returns the mark without a click handler when the
session is refused (mute.rs:174). The status dot already handles the same state by naming the hold
(`crates/gui/farhelm-gui/src/session_list/seen.rs`, `dot`).

To verify, read those lines, or draw the menu of a session whose environment is in `Deleting` with a failure and compare
the help of Rename and Delete.

Fix: give these items the same reason the lifecycle items show, using the deletion's own words when that is the cause,
and let the bell drop "Unmute" and state the reason while it is held. It is also worth asking whether pinning, muting
and grouping, which the helm stores by itself, need to wait for a sandbox at all.

Confidence: confirmed from source.

Suggested bucket: `other`. Nothing is lost, and ending the hold frees the items.

Possible cover: R-4S0RT says sessions being deleted have "their actions unavailable", which accepts the blocking and
says nothing about explaining it. R-08Z5Q says Rename checks the flag directly.
`trailing-seen-dot-hardcodes-busy-on-delete-failure.md` is about the status dot's wording only.
`hidden-row-yolo-question-disables-header.md` is about the open session's header.
