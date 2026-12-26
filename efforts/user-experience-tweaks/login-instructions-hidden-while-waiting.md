# Login instructions that a server prints are not shown while Farhelm waits for the login

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A company server prints "open this address and enter this code" and then asks to press Enter when done. Farhelm's
sign-in box shows only the last question, with an answer field, and not the address or the code it refers to. A server
that prints its instructions and then just waits gets no box at all: Farhelm says "connecting to the host...", stops
after 20 seconds and tries again. The text appears afterwards, inside the error of an attempt that is already over.

## Details

Suggested bucket: `high`. For servers with such a login the host cannot be connected from Farhelm at all. The way around
it is to log in from a terminal first. How common such servers are among users is not known.

A question carries only the prompt that SSH passes to the helper and a flag
(`crates/farhelm-helm/src/ssh_sign_in.rs:725-741`). What SSH prints goes into a tail of two lines
(`crates/farhelm-helm/src/transport.rs:819-858`) that is read only for failures. The form draws the prompt alone
(`crates/gui/farhelm-gui/src/sign_in_form.rs`, about 215-230), and the connecting state shows a fixed phrase
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, about 494).

Fix: attach what SSH has printed so far to the open question, and show that text, with a usable link, while a sign-in
waits without a question. The text comes from the host, so it has to be drawn as the host's words.

Confidence: likely. Farhelm's side is confirmed from source. The unverified premise is that OpenSSH prints such
instructions to its error output instead of passing them to the helper with the question.

Possible cover: Tailscale's own check link is covered by `tailscale-ssh-browser-check-link-hidden.md` and the plan
`ssh-sign-in-completes`, which recognizes only links at Tailscale's address. That plan proposes for R-REZPK the accepted
gap "Links at other addresses, such as a self-hosted control server's, are not recognized." Once it lands, that sentence
may cover links printed before any question. It says nothing about instructions that belong to a question. R-SGMFC keeps
SSH's output out of the live connecting text and does not discuss this result.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
