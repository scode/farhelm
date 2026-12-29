# The take-back regression test misses the only interval where the pending request alone protects a listed message

Reviewed commit: d4c66c2ea7efafc078eec27413574674aba2314a

## TLDR

The test would pass even if quitting stopped warning about a message being taken back from a saved queue.

## Details

Review messages-13/l8 at d4c66c2ea7efafc078eec27413574674aba2314a

crates/gui/farhelm-gui/src/direct_agent/tests.rs:3815-3822 checks loss while State::Sending independently qualifies
under outbox.rs:85-89,114-116. Only afterwards at tests.rs:3826-3832 does h.send list the ID and automatically
acknowledge its save (tests.rs:316-331,469-472). That branch checks only the pending indicator. The negative assertion
at 3843 follows reattachment, when the request is already settled. Removing the requested() disjunct at outbox.rs:87
would leave both loss assertions passing. Assert replacement_loss and unfinished after the listing before disconnect in
the listed branch. The original predicate also allowed this test to pass on sending alone.

Suggested bucket: other, test coverage gap. Confidence: confirmed by static control flow.

Possible coverage: none
