# The card over a session on an unreachable host has no way to try again now

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A laptop wakes without its VPN, and a remote session's host becomes unreachable. The user reconnects the VPN and looks
at the session. A card says that Farhelm will reconnect automatically, but nothing on it changes, and there is nothing
to press. The next try can be 45 seconds away. Farhelm has a Retry for the host, but only in the host's menu, and the
card doesn't say so.

## Details

Bucket: `other`. The wait is bounded and Hosts has the action, but this is a common moment.

After quick retries for about a minute (`CONNECT_BACKOFF`, `crates/farhelm-helm/src/manager.rs`, line 120), an
unreachable host is tried every 45 seconds (`REPROBE_INTERVAL`, line 145), and one try may take 20 seconds (line 205).
These later tries are not published, so the card shows no activity.
`crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (drawing code from about line 389) adds only Resume, Open Host
settings and Sign in. `crates/gui/farhelm-gui/src/hosts/offers.rs:621` offers Retry in the host's menu in every phase
but a running deletion. The session list's attention rows offer only Details for such a host
(`crates/gui/farhelm-gui/src/session_list/attention.rs:77-78`).

R-HJNNB specifies retries followed by slower re-probing, and doesn't rule out a control. `phase::remedy`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, about line 680) gives such hosts no remedy because "telling the
user to act would invent work"; that is about advice.

A fix: a Try now button on the card for an unreachable host that sends the existing Retry and shows that a try is
running and how it ended. After a long outage, the card could add that a host that is gone can be removed in Hosts,
which also clears its sessions (R-5P8XB). Confidence: confirmed from source. That nothing retries when the network
returns or the computer wakes rests on a text search.

This came from the whole-product user-experience review. It was read from source and not reproduced.
