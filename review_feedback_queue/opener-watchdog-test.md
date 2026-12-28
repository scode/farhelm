# Tunnel timing test follows the production timeout even if it exceeds the channel watchdog

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test would miss a browser wait long enough to disconnect the window.

## Details

### Source from `transport/l1`

Change under review: 584e06dae3df01583d396077c4708a74637f03a8

Location: `crates/farhelm-helm/src/tunnels.rs:1439`

Confirmed from source. crates/farhelm-helm/src/tunnels.rs:369,489,1439-1458 advances by OPENER_LIMIT itself minus a
second then two seconds, resumes real time and allows ten more. Increasing that constant past the 30s watchdog
(crates/farhelm-helm-client/src/channel.rs:21-25) leaves the expected literal “10 seconds” unchanged and advances past
the new limit too. Assert the intended 10s independently and check completion at the paused deadline before resuming.
Current production limit is correct.

Suggested bucket: other, regression coverage only. Confidence: confirmed.

Possible cover: none

Proposed drop: none
