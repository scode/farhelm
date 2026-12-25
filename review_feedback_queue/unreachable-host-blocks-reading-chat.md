# A dropped host locks the user out of a chat that is already on screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is reading a long answer from an agent on a remote host and has half a prompt written. The network drops. The
pane dims under a 'Session unavailable' card. The wheel and the page keys do nothing, the text they had selected is no
longer selected, and the prompt editor is gone. All of that text is already in the app, but the user can neither read it
further nor copy it until the host is back. Nothing says that the draft is safe.

## Details

Bucket: `high`. A dropped network is ordinary with remote hosts, and it blocks reading and copying for as long as it
lasts. The draft comes back when the host does, while the app stays open.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`crates/gui/farhelm-gui/src/session_pane.rs:627-631` makes the whole set of terminals and chat inert while the card
shows. The chat then draws a scrim that takes every press, hover and wheel turn (`direct_agent/view.rs:10182`,
`terminal/chrome.rs:400-413`), and the card's layer fills the pane with its own scroller
(`session_pane/unavailable.rs:510-566`). The transcript stops being a focus stop, so its page keys go too
(`view.rs:9751-9775`), and a selection is dropped when the view goes inert. No editor is drawn (`R-F20D9`); the draft is
kept for the running app (`R-F8PMQ`), which the card does not say.

Verify with the existing view tests about an inert view, or by making a host unreachable while a long transcript is
open.

Fix: keep reading, selecting and copying available, for example under a banner instead of a covering card, with input
still refused. At least say on the card that the unsent prompt is kept. The same may be wanted for terminals, which
share the card.

Confidence: confirmed from source, not observed. Possible cover: `R-WHJ9X` (`CONTRACT/session-view.md`) specifies an
open terminal staying 'dimmed and inert beneath the card, clearly not live'. It gives no reason for refusing to scroll
or copy, and it speaks of terminals.
