# During Farhelm's own update a session's card says the host isn't responding

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is typing to an agent on a remote host. Without warning the terminal is covered by a card reading 'Session
unavailable' and 'buildbox isn't responding. The session is still running there, and Farhelm will reconnect
automatically.' They suspect the network or the machine. In truth Farhelm is restarting its own program there for an
update, often one it started by itself. The card goes away when the update is done.

## Details

`notice()` in `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:285-325` words a connecting and an unreachable
host alike from the host's state. It does not look at the host's update run, although the attention list does (R-AYWDD).
Neither an automatic nor a manual Update announces the interruption.

Verify: draw the card for a connecting host with a running Update. Fix: say 'Farhelm is updating buildbox. Your session
keeps running and will be back in a moment.' while an update runs.

Suggested bucket: `other`, because it is normally brief and ends by itself, but it happens on each remote host after an
app update.

Confidence: Confirmed from source for the words and the missing link. How long the card stays was not measured.

Possible cover: R-AYWDD covers only the attention row. The filter for brief glitches was not applied because the trigger
is ordinary.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
