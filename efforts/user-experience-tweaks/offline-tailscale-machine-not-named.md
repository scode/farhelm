# Farhelm does not say that Tailscale already reports a machine as offline

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's work machine is asleep. Farhelm asks Tailscale for its address, starts ssh and gets no answer. After 20
seconds the text blames the SSH sign-in. Tailscale's own window plainly shows the machine as offline, and Farhelm had
just asked Tailscale about that machine.

## Details

Suggested bucket: `other`. It makes an ordinary outage harder to recognize, on Tailscale hosts only.

The peer record that the helm reads holds only the name, the addresses and the keys
(`crates/farhelm-helm/src/ssh/tailscale.rs:646-656`), and the lookup never considers whether the peer is online.

Fix: read the online flag and use it to word an attempt that failed or timed out: "Tailscale reports this machine as
offline." Do not refuse to try, because the flag can lag. The sentence that blames the sign-in is a separate item from
the same review; this one is about using a better source where it exists.

Confidence: likely. The missing field is confirmed from source. The unverified premise is that `tailscale status --json`
carries an online flag for each peer.

Possible cover: none found.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
