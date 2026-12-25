# Allowing a remote host's local-network links without asking makes its localhost links open the wrong machine

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote host starts a web server and asks to open http://localhost:5173. Farhelm's card explains that
opening it directly would reach your Mac and offers Tunnel and open, which works. Tired of cards, you turn on "Open
local-network links without asking" for that host, or choose Always allow on a card for some other local address. From
then on the agent's localhost links open on your own Mac, where nothing answers or a different project does. No card
appears, no tunnel is offered, and the agent is told that the page opened. The switch's help does not say that this will
happen.

## Details

`ask_with_answer` in `crates/farhelm-helm/src/approvals.rs` works out that a tunnel is available for a remote host's
loopback link (lines 487-489), and then returns `Allowed::Raw` when the host's local-links permission is on (lines
490-497), before any card exists. The raw URL opens in the user's browser.

The switch's help is `LOCAL_LINKS_HELP` in `crates/gui/farhelm-gui/src/hosts/settings.rs:510`: "Allow agents on this
host to open localhost and private-network links in your browser without asking." It does not say whose localhost.
Always allow on a card for another local address, whose help is "Stop asking about local-network links from this host"
(`crates/gui/farhelm-gui/src/approvals/model.rs:1355`), turns on the same permission. That button is withheld on a card
that offers a tunnel, so the user never sees the two together.

A fix could keep the card for a remote host's link that a tunnel can carry, even when the permission is on. That changes
R-CQK03 and is a product decision, because the user asked for no cards. Opening the tunnel without a card would
contradict R-QPRBB and needs the tunnel consent. The least fix is to say in the switch's help and in Always allow's help
that on a remote host localhost links will open on this Mac, not on the host.

The user can get the page by Cmd-clicking the link if the agent printed it, or by turning the switch off.

Confidence: confirmed from source for the Mac app. Suggested bucket: `other`, since it needs an opt-in switch and is
easy to undo. `high` is arguable, because the switch looks made for exactly these links.

Possible cover: R-QPRBB (`CONTRACT/open-url-and-tunnels.md`: "Link permissions that open without a card open the raw
URL; they never create tunnels") and R-CQK03 specify the behavior and give no reason. R-70868 accepts that such a host
can make the browser load addresses on the user's machine, which is about trust. The user guide states it
(`website/src/content/docs/docs/using/approve-agent-requests.md:149`), so the behavior is known, but the app does not
tell the user at the switch.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.

Nothing points back to the earlier choice when the wrong page opens, which can be long after a card for a private
address such as http://192.168.1.20 was answered with Always allow.
