# When a listing times out, the message warns about retrying, although retrying is harmless

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's laptop goes to sleep while an agent on a remote host lists the sessions. After 30 seconds the command says that
the request may or may not have reached the helm and that "a retry may or may not repeat the request". Repeating a
listing is harmless, and trying again once the laptop is awake is the right thing to do. The message hints at a risk and
does not say to check that Farhelm is open.

## Details

`answer_budget_expired` (`crates/farhelm-supervisor/src/service/agent_relay.rs:488-516`) adds advice only for requests
that change something. Its own comment calls the shared sentence "no advice at all". The two neighbouring failures of a
listing, no helm connected and connection lost, do say "open Farhelm and check that this host is connected, then try
again" (`crates/farhelm-proto/src/lib.rs:3211`).

Fix, for a listing: "Farhelm did not answer within 30 seconds. Nothing was changed. Check that Farhelm is open and its
computer is awake, then try again." `crates/farhelm/tests/e2e/agent_relay.rs:590-618` pins only "did not answer".

Suggested bucket: `other`, because it is easy to recover from.

Confidence: confirmed from source for the text. That a sleeping computer takes this path and not a closed connection is
likely, not verified.

Possible cover: R-56C4C says that the message must not claim delivery, which the proposed text respects. FILTER.md's
rule on rare diagnostics needs a rare trigger, and a sleeping laptop is not one.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
