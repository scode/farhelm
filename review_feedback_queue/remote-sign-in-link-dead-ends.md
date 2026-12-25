# Signing in to a tool on a remote host ends at a dead page, and the link card does not warn

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user signs in to a tool such as Codex inside a session on a remote host. The tool opens its sign-in page, Farhelm
shows a card to open a link in the browser, and the user allows it. They sign in on the public site. The site then sends
the browser to an address on localhost, which now means the user's own computer. Nothing listens there, so the browser
shows a connection error, and the tool on the remote host keeps waiting. Farhelm brought the user to this page and says
nothing about why it failed or what to do, such as using the tool's sign-in with a code.

## Details

Bucket: `high`. Signing in on a new remote host is an ordinary first step, it cannot be completed this way, and the
failure appears outside Farhelm with no explanation.

Farhelm sets `BROWSER` in sessions so that tools open links through it (`R-S89FH`). The card for a link shows only the
site and the URL (`crates/gui/farhelm-gui/src/approvals/model.rs:416-426`). Its notes about local addresses
(`model.rs:108-133`) and the helm's tunnel offer (`crates/farhelm-helm/src/approvals.rs:481-490`) look only at the
link's own host. The localhost address is inside a parameter of a public link, as encoded text.

`docs/harness-drift-tests.md:128-141` records that Codex 0.179.0 listens on localhost port 1455 for the callback and
forwards its authorization URL, and that Claude Code 2.1.353 sent a script an authorization URL with a localhost
callback. A Claude Code limitation there keeps some of its links from reaching Farhelm at all, so Codex is the clearer
case.

A fix looks for a redirect address on localhost in a link from a remote session and adds a note, such as "This sign-in
returns to localhost on build-box, which your browser can't reach. Use the tool's code or device sign-in if it has one."
Forwarding the callback would be a new feature.

Confidence: likely. The card's content and the missing forwarding are confirmed from source. Which tools use a localhost
callback in a remote session rests on the drift test document and was not observed.

Coverage: `R-P137J` accepts that login callbacks are not forwarded. It says nothing about warning the user, which is
this item.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.

The drift test `crates/farhelm/tests/e2e/real_agent_capture/drift/browser_opener.rs` shows that `codex login` uses
Farhelm's BROWSER command (lines 30-38), that Codex listens on localhost:1455 on the host (150-160), and that its link
carries a `redirect_uri` on localhost. A localhost tunnel does not help, because it listens on a port that the system
picks (R-QHW81). The check must stay a hint about the URL and must not change what is opened.

The documentation should say the same. `website/src/content/docs/docs/using/approve-agent-requests.md:128-129` presents
login flows as routed automatically and mentions the limit only at the end of the section.
`website/src/content/docs/docs/agents/codex.md:13` says to sign in "as usual". If Codex itself already explains the
alternative in the terminal, `other` fits better; that was not checked. The summary line of R-P137J marks the missing
forwarding as accepted.
