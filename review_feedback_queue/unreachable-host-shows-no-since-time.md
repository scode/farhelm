# Nothing says since when a host has been unreachable

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user returns after a weekend. A host reads "Unreachable, retrying" and one of its sessions reads as working. Did the
host drop a moment ago because the laptop just woke, or on Friday night before the agent finished? Neither Hosts nor the
session says. The only age shown for the session is the time since its last activity, which is easily taken for the age
of the information.

## Details

Suggested bucket: `other`. Nothing shown is wrong, but the missing time matters whenever a host is down.

The unreachable state carries a cause and an error and no time (`crates/farhelm-helm/src/manager.rs:5304-5318`), and the
connecting state has none either. No field for the last contact was found in the protocol, the helm's host list or the
app. The band over an unreachable session shows the time since the session's activity
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, `Band::of`). A suspended environment, by contrast, shows when
that was noticed.

Fix: keep the time when the last connection ended, stored so that it survives a restart, and show "Unreachable since Fri
22:14, retrying" in Hosts and "as of Fri 22:14" beside last-known session states.

Confidence: confirmed from source, with the absence resting on searches.

Possible cover: none found.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
