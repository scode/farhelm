# Upload progress test timeouts omit whether the run is still held on the expected step

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A failed progress test does not tell the maintainer whether the upload is still running or setup stopped before the
expected notification.

## Details

Review report hosts-2/f1 on 6ad4c0a7a6b150a2baaeb06da0880538345cff68

In crates/farhelm-helm/src/provisioning.rs:8365-8368 and 8386-8389 the bounded waits panic with fixed expectations. The
initial view and subsequent running-step assertions occur only after successful waits. The final wait at 8407 also uses
the generic panic at 1664-1668. The test checklist requires reporting whether the fixture premise still holds on
timeout. Inspect each timeout branch. While the harness is alive, report the run, step status and message, and whether
the report channel remains open where available, using try_wait_finished for the last wait.

Suggested bucket: other, test diagnostics only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
