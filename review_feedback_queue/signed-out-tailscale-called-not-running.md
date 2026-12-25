# A signed-out Tailscale is reported as "not running"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user's Tailscale login expires. Tailscale is still open in the menu bar. Every Tailscale host in Farhelm becomes
unreachable with "Tailscale is not running. Start Tailscale and retry." The user sees Tailscale running, restarts it and
gets the same message.

## Details

Suggested bucket: `other`. It is uncommon, and Tailscale's own window shows the cause.

Every backend state other than "Running" gets this one sentence (`crates/farhelm-helm/src/ssh/tailscale.rs:458-461`),
and the real state is shown nowhere. The tests cover only "Stopped".

Fix: word the known states, for example "Tailscale is signed out. Sign in to Tailscale and retry.", waiting for an
administrator's approval, and still starting. Name any unknown state in the message. To verify, feed the status fixture
a state of `NeedsLogin`.

Confidence: likely. The single sentence is confirmed from source. The unverified premise is that
`tailscale status --json` reports a signed-out client with a backend state such as `NeedsLogin`, which is from general
knowledge of Tailscale.

Possible cover: none found. R-0GZCQ asks for actionable errors.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
