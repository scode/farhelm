# A host managed by another Farhelm keeps saying "connected now" long after that Farhelm was quit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's desktop took a host over from their laptop. The laptop shows that the other Farhelm is "connected now". The
user shuts the desktop down for the weekend and goes back to the laptop. It still says "connected now", so they conclude
that Farhelm is running somewhere, or hold back from Take over because it seems to interrupt live work. The word was
true only when the laptop last tried to connect.

## Details

Suggested bucket: `other`. The information is wrong, but it concerns only people with two installations, and Take over
still works.

An ownership refusal publishes the owner's state and then waits for a press with no timer
(`crates/farhelm-helm/src/manager.rs:5211-5233`). The row prints the stored flag as ", connected now" without a time
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:562-579`). Only Retry, a settings change or a restart refreshes it,
and the row does not say so.

Fix: record when the refusal arrived and write "was connected when checked at 14:32. Choose Retry to check again.", or
refresh the owner's state during the ordinary background checks without trying to take the host.

Confidence: confirmed from source.

Possible cover: R-Y54PP says that ownership refusals are not tried again, because waiting cannot answer a question only
the user can. That explains the waiting and says nothing about the word "now".

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
