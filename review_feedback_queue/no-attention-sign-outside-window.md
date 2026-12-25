# With the sound off, nothing outside Farhelm's window shows that an agent is waiting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user mutes the laptop, starts three agents and works in a browser that covers Farhelm. An agent asks a question. The
bell plays into silence, once, and the Dock or taskbar icon looks the same as before. The user has to keep switching
back to check. The only alternative is to sign up for phone alerts, for someone sitting at the same screen.

## Details

`sounds::play` (`crates/gui/farhelm-gui/src/sounds.rs`) is the only signal the app gives outside its window. A search of
`crates/gui` and `crates/farhelm-desktop/src` for Dock tiles and badges, attention requests, window title changes and
system notifications found none.

Fix: the smallest step is a Dock badge, or an attention request, while a session waits and the window is inactive,
cleared when the session is seen.

Confidence: confirmed by search that nothing of the kind exists. Suggested bucket: `other`: a missing convenience with a
workaround.

Possible cover: R-7GGBZ (`CONTRACT/notifications-notices.md`): "Apart from ntfy waiting and blocked alerts, desktop or
operating-system notifications are not part of v1." It scopes system notifications out without giving a reason, and does
not say whether a badge or an attention request counts as one. If triage reads it as covering those, this item can be
dropped. The TODO.md entry "Investigate harness-native notifications" (Maybe later) is related.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
