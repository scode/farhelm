# Saving credentials for an offline host reads like a fault

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You choose a GitHub token or an API endpoint for a server that is asleep or unreachable and press Save. Everything works
as designed: the choice is stored and Farhelm sends it the next time the server connects. The dialog says only
"Credentials saved, but delivery to the host couldn't be confirmed." You cannot tell whether something went wrong,
whether to save again (Save is no longer available), or whether anything will happen by itself.

## Details

`push_host` returns `HostCredentialDelivery::Unconfirmed` immediately when the host has no live connection
(`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1558-1561`). The same value also stands for a connection
lost during delivery and for a save that a later one superseded (`crates/farhelm-proto/src/ui_channel.rs:1270-1274`).
The form draws one fixed sentence for all of them (`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:954-958`),
and `hosts/settings/tests.rs` (`a_done_save_says_whether_the_host_received_it`) pins that sentence for connected and
offline hosts alike.

The page never explains the offline case beforehand either: `INTRO`
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:91`) and `GITHUB_HELP` (`:97`) do not mention it. The Tunnels
page of the same dialog does (`hosts/settings/tunnels.rs:31`, "If it is offline, the new tunnels take effect the next
time it connects"), and so does the website's Manage hosts page.

Fix: give the reply a separate answer for "no connection, nothing was sent", which the helm knows for certain, and word
it like "Credentials saved. Farhelm will send them when this host connects." Keep the present sentence for interrupted
and superseded deliveries, and promise nothing when the host's identity changed meanwhile. A sentence in the page's
intro would help before the save.

Confidence: confirmed from source. Suggested bucket: `other`, because nothing is lost and the delivery happens by
itself. Possible cover: R-KRECB says to distinguish unconfirmed delivery, "including a skipped, interrupted or offline
attempt", from a failed one, and R-WTKZZ promises delivery at the next connection. Neither accepts leaving the user
without that information.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
