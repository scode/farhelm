# A refused check request for one host hides even newly received logout warnings for other hosts in Settings

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

A refused check request for one host hides even newly received logout warnings for other hosts in Settings.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l12` at `crates/gui/farhelm-gui/src/settings/containers.rs:564-582`.

In crates/gui/farhelm-gui/src/settings/containers.rs:269-281,790-798 a refused request persists until the same host gets
a new result, disappears, or Refresh starts. Lines 564-582 replace all rows, including the new :490 warning and remedy,
even if a different usable host just reported lingering off. Trace the two-host sequence in containers_tests.rs:454-495
with an off result for build-box. This requires request failure (e.g. a transient registry read error at
crates/farhelm-helm/src/environment/podman_probe.rs:1747,1948-1954 returned via hosts.rs:2266-2269), not a failed Podman
command. The pre-existing replacement behavior now suppresses information promised by
CONTRACT/environments-containers.md:276-280 R-8A4M7. Keep the refusal readable beside other hosts’ warnings or scope it
to the affected row.

Suggested bucket: other, missed advisory until Refresh or recovery. The launcher remains available.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
