# Turning on "Tailscale host" for a machine with ordinary SSH fails without a remedy and cuts off a working host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a server on their tailnet that they already reach with ssh. In Add host they tick "Tailscale host", which
describes the machine exactly. Farhelm answers "Tailscale does not advertise SSH host keys for that node." Unticking the
box would work at once, but nothing says so. Another user turns the same switch on for a host that is already connected.
The change is saved without a check, the host disconnects, its sessions become unavailable, and their cards show the
same sentence. The switch's help says only that changing it reconnects the host.

## Details

Suggested bucket: `high`. It is a predictable dead end of the feature, and it can take away a host that worked.

The sentence is at `crates/farhelm-helm/src/ssh/tailscale.rs:700-704`; the errors just above it (690-699) do say what to
do. `set_tailscale` (`crates/farhelm-helm/src/hosts.rs:1256-1305`) checks only the form of the address and Podman use
before it saves. The help is at `crates/gui/farhelm-gui/src/hosts/add.rs:1629` and
`crates/gui/farhelm-gui/src/hosts/settings.rs:1832`.
`website/src/content/docs/docs/get-started/add-a-remote-host.mdx:47` states the requirement and does not say how to meet
it.

Fix: add the remedy to the message, for example "Turn off Tailscale host to use ordinary SSH host-key checking, or
enable Tailscale SSH on that machine." Check the peer before saving the switch and refuse with the same text, leaving
the working connection alone. To verify, use a status fixture with a peer that has no host keys.

Confidence: confirmed from source. That machines with ordinary SSH may advertise no key is stated by R-FQ3VN.

Possible cover: R-FQ3VN (`CONTRACT/hosts-connection.md`) names such a machine as a known gap that "cannot be verified
this way", and promises "an actionable error" for a host Tailscale cannot verify. This error names no action, and the
rule does not mention saving the switch on a working host.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

The neighboring errors in the same function do name a next step, for example "Enter its node name or Tailscale IP." When
the box is cleared, the name must resolve through the user's own DNS or SSH configuration, which the advice should
mention.
