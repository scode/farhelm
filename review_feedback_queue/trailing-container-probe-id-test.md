# Container probe test misses loss of the raw ID when the former holder releases it

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass even if the check loses the ID the user needs to compare in Hosts when no holder is confirmed.

## Details

Review report identity-2/l6 on 28be901a6d80ed70d82694ea6382bad807dcb07d

In crates/farhelm-helm/src/hosts.rs:6778-6791 the first check requires a holder, but after adoption chained JSON
indexing yields null even when duplicate_identity itself is missing. The plain fallback reason can remain correct
independently. The later full comparison at 6806 onward has a confirmed holder again.
crates/farhelm-proto/src/ui_channel.rs:2467 tests serialization with a manually supplied value, so it cannot catch
omission by the producer. Compare the complete unconfirmed refusal or also assert that duplicate_identity.identity still
equals "prod 1" and the surface is ContainerCheck. The current producer in environment/podman_probe.rs:1578-1586 does
retain the ID. This settles the lead as a test gap only.

Suggested bucket: other, regression coverage only.

Confidence: confirmed from source, no execution.

Possible cover: R-PD32Z (corrected to the check rule, since R-Y8CT1 governs the separate recipe projection), R-TDJDG

Proposed drop: none
