# The Linux app's approval card calls a remote host's dev server the user's own machine

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the Linux desktop app, an agent on a remote host asks to open its dev server's localhost address. The card says that
the link points to the user's own machine or local network. The user presses Allow and gets an error or an unrelated
program on their own computer.

## Details

Bucket: `other`. The wrong page opens; no loss is established, and on Linux the app has no installer.

NOTE: This file used to hold a second finding, that a click on a printed localhost link opens the user's own computer
unwarned. The maintainer accepted that on 2026-12-24 (R-47Y29, and `TRIAGE_OUTCOMES_ARCHIVE.md` under this file's name).
The approval card was added a day later and hasn't been decided.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds the approval card for the same
kind of link. In the Linux app, an agent on a remote host starts a dev server and asks to open its localhost address.
The card says "This link points to your own machine or local network. It needs separate permission even when public
links are allowed." The user expects the agent's page, presses Allow, and gets a connection error or an unrelated
program on their own computer. Always allow then repeats this for later links with no card.

`tunnel::offer` returns `NotOffered` on Linux (`crates/gui/farhelm-gui/src/approvals/tunnel.rs:47-53`), so the card
falls back to the local-network note (`approvals/model.rs:166-173`, words at `108-133`). The request already says that a
tunnel would apply (`tunnel_available`, `crates/farhelm-helm/src/approvals.rs:487-489`), so the card can tell that the
server is on the other host. On the Mac the same request explains that the port is on that host and that opening it
directly would reach this Mac. A fix gives Linux the same explanation without the tunnel answer. The test
`link_cards_offer_the_answers_their_kind_and_platform_allow` pins the present fallback. `R-34JY5` limits the tunnel
answer to the Mac app and does not cover the explanation. Suggested bucket: other. Confirmed from source, not run; main
at `f3cacd97a` still has it.
