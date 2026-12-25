# A phone alert for a local session says "on this machine", which names nothing on a phone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The phone shows "Fix login tests on this machine is waiting for you". The user is holding the phone, so "this machine"
is odd at best. Someone whose desktop and laptop send to the same topic cannot tell which one to go to, since the
alert's title is only "Farhelm". Sessions on remote hosts do name their host.

## Details

`host_display_name` returns the fixed words "this machine" for a local host without an alias
(`crates/farhelm-helm/src/aggregate.rs`, about 133), and `deliver` puts them in the alert
(`crates/farhelm-helm/src/ntfy.rs`, about 978). Several tests in `ntfy_tests.rs` pin the text (1139 and others). Giving
the local host a name of its own avoids it, but the ntfy form does not say so.

Two computers can come to share a topic when a configuration export that includes credentials is imported on a second
one, or when the user types the same topic on both.

Fix, for alerts only: leave the host out when the local host has no name of its own ("<title> is waiting for you"), or
use the computer's name. The second adds data to what is sent, so the disclosures would have to mention it.

Confidence: confirmed from source and tests. Suggested bucket: `other`: the title still identifies the session for most
users.

Possible cover: R-645Y8 (`CONTRACT/notifications-alerts.md`) says that the alert carries the host's display name. It
gives no reason for the local host's default words.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
