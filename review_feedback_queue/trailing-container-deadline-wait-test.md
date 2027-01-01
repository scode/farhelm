# The container deadline test can hang waiting for the first check, retry exhaustion or reconnection

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression in the retry ladder can strand the test instead of reporting which host failed to progress.

## Details

Review report provision-1/l6 on 300461a4756f61758ffb2e21a7a6bed1b3aa5bd8

Extended to the final reconnection. The paused-time test bounds the first connection_failure but waits without deadlines
for a provider check, both Unreachable states and the place to reconnect. manager.rs:21439-21443 and 22519-22528 via
3120-3134 await watch predicates. A live actor stuck retrying can keep the sender open indefinitely. Bound each in
simulated time as at 22932 and include the check count and both current states on expiry, including the already bounded
wait at 23022.

Suggested bucket: other, test failure reporting only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
