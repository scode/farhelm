# The helm reports a changed machine or account for a warning from before restart even if neither changed

Reviewed commit: 99390b724219f431ee05c0b40378578c128228eb

## TLDR

Retrying a saved logout-warning request after the helm restarts can falsely report that the host now reaches another
machine or account. The request is correctly refused.

## Details

Review environment-2/l4 at 99390b724219f431ee05c0b40378578c128228eb

crates/farhelm-helm/src/hosts.rs:2587–2595 passes the request target into environment/podman_probe.rs:1936–1950. The
per-process value at :1322–1325 is part of every target at :1895–1902. A different target is therefore insufficient
evidence for the definitive message at :2223–2230. See environment/podman_probe/lingering_tests.rs:703–709 where the
real route accepts a request for the same host and identity from another service instance and tests only status. Check
the response text there. Use wording allowing for an expired warning, or distinguish the helm generation.

Suggested bucket: other, incorrect HTTP diagnostic. Confidence: confirmed by source for the route. No assumption that
the desktop automatically retries across reconnect.

Possible coverage: R-1PB86 requires rejection across restart but does not require attributing it to a machine change.
