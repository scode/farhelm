# A remote dev server's localhost link asks again every time

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac, the user develops a web app on a remote host. Whenever the dev server or the agent opens
http://localhost:5173, Farhelm shows a card with Tunnel and open, Open and Deny. The user accepted the tunnel warning
long ago and picks Tunnel and open every time. Other link cards offer Always allow; this one does not and does not say
why. The host setting that looks like the answer opens the link on the Mac itself, where the server is not running.

## Details

`crates/gui/farhelm-gui/src/approvals/model.rs:1322` adds the Always allow answers only when no tunnel is offered.
Leaving out today's grant is right, because that grant opens the raw address on the Mac. What is missing is a grant to
tunnel. The first tunnel already needs a separate, saved consent (R-Z0J91).

A fix could offer "Always tunnel localhost links from this host", or stop asking for a port whose tunnel is already open
for that session, which adds no new exposure. The smallest fix is a sentence on the card that says why it cannot be
remembered.

Confidence: confirmed from source. Suggested bucket: `other`: one click per page opened.

Possible cover: R-QPRBB (`CONTRACT/open-url-and-tunnels.md`) says that link permissions "never create tunnels", with no
reason in its detail, and the guide `using/approve-agent-requests` says the same. A tunnel does extend what the browser
trusts (R-NM54E), which may be the reason for asking each time; triage should decide. Two items from this review,
`local-links-switch-bypasses-tunnel` and `local-links-switch-bypasses-tunnel`, describe the host setting opening the
wrong machine and should be decided together with this one.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
