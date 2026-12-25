# 'Credentials not delivered' never says how to send them again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server was too slow or its disk was full, so a GitHub token or endpoint could not be put on it. Farhelm turns the host
amber and says "Credentials not delivered" with the reason. You fix the cause and look for a way to send them again. The
host's details give no advice. Its Credentials page shows your choice as if all were well, with no Save to press,
because the choice is already stored. Farhelm will not try again while the host stays connected, and new sessions go on
starting without the token.

What works is Retry in the host's menu, described as "Reconnect to this host now", on a host that is shown as connected.

## Details

Delivery runs at a connection, at a save that changes the host's choices, and when a credential's value is replaced
(`crates/farhelm-helm/src/provisioning/credential_delivery.rs:1244`, `:1341`, `:1549`); R-JP9V3 states that there is no
periodic retry. The failure reaches the user as `HostView.credential_warning`. The Hosts details add "Credentials not
delivered: <reason>" (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:296-301`) and `remedy` returns nothing for a
connected host (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:690-704`). In the GUI's shipped code only the
attention list (`session_list/attention.rs:300-303`), the host rail (`session_list/host_rail/status.rs:84`) and that
details line read the warning. The Credentials section of Host settings never does.

In that section `can_save` requires a selection that differs from the stored one
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:618-628`), and the helm commits the choice before it tries to
deliver it, so Save stays unavailable after a failure. The result line of the failed save is gone once the dialog
closes. Retry in the host's menu is offered on a connected host (`hosts/offers.rs:622`), says "Reconnect to this host
now" (`hosts/menu.rs:337`), and drops and redials the connection, which runs a delivery pass.

Fix: show the standing warning at the top of the host's Credentials section with a button that sends the stored choices
again, or let Save resend while the warning stands. At the least, end the details line with "Choose Retry from this
host's menu to send them again."

Confidence: confirmed from source. Suggested bucket: `other`: a failed delivery on a live connection is uncommon and the
failure itself is well shown. One reviewer argued for `high`, since sessions stay without working credentials meanwhile.
Possible cover: R-JP9V3, R-42X20 and R-HK5RP specify when delivery is tried again and R-WTKZZ lists where the warning
shows; none accepts leaving the user without a next step.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
