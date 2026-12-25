# Hosts details show the same long connection error twice for an unreachable host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A laptop is off the VPN and several hosts are unreachable, so the user turns on Details in Hosts to see why. Each host
shows "Last connection error" with a paragraph that starts with the command that ran and ends with the error, and below
it the same error again as a plain line. The user compares the two for a difference that does not exist, and a few hosts
fill the whole panel. While the next attempt runs, the lower line can carry the text yet again as "last error".

## Details

Suggested bucket: `other`. It is clutter that hides the useful part. Nothing shown is wrong.

The host row draws the stored connection failure when Details is on or the host was chosen
(`crates/gui/farhelm-gui/src/hosts.rs:1069-1109`) and then the phase's evidence. For an unreachable host the evidence is
the state's last error (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:514-520`). The helm builds the stored
failure from that same error, as the command, a separator and the error
(`crates/farhelm-helm/src/manager.rs:5740-5754`), so for a failed SSH dial the second text is always contained in the
first.

Fix: when the row already shows the connection failure, leave out the evidence line or replace it with a short sentence.
To verify, open details for a host with a failed dial and compare both texts.

Confidence: confirmed from source for SSH dial failures.

Possible cover: R-FNM4N keeps the last failure "separately from current progress", which explains two places while a
retry runs. For a settled unreachable host both lines are the same failure, and the rule does not ask for that.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
