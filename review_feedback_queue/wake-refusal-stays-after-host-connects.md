# The launcher keeps saying to wait for a host that is already connected again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user launches on a suspended sandbox and it does not connect in time. The launcher comes back with "This host is
unavailable. Wait for it to reconnect before launching" or "did not connect within 60 seconds; try again when it
connects". The user leaves the dialog open and waits. Seconds later the host connects, but the red message stays and
still says that it is unavailable. The button works, yet nothing says so. In Restart with, nothing else in the dialog
shows the host's state.

## Details

`wake_refused` stores the words as `Note::WakeRefusal` (`crates/gui/farhelm-gui/src/launcher/view.rs:3544-3553`), and
the alert uses that note ahead of any live reason (`:3141-3147`). It goes on an edit (`changed`, `:1116-1132`), a new
press, an applied template, or when Settings closes and the message had a link there (`:3567-3573`). A change of the
host's state never clears it. In New, Clone and Replace with, the host's state in parentheses disappears from the footer
once it connects, which is a quiet hint. Restart with takes the host's name from the session's row without a state
(`:2160-2173`), so it has no such hint.

Fix: once the host is connected, drop the note or replace it with "The host is connected now. Press Launch to try
again.".

To verify, fail a wake, push the host as connected, and read the alert.

Confidence: confirmed from source. Suggested bucket: `other`; the user can press again at any time and loses nothing.

Possible cover: R-TFC91 and R-HPPWE say that the alert appears, not how long it stays. The plan
`host-settings-keep-edits` rewords the first sentence for hosts that need the user, and the new words would stay just as
long.

Found by the whole-product user-experience review. Source reading only; nothing was run.
