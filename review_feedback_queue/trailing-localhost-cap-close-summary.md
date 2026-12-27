# The localhost cap summary omits counting through queued close, allowing early release under backpressure

Reviewed commit: bb7163d9a52f13c69e9188e1c3a94ccc7f35bd3e

## TLDR

Following the short rule alone could let canceled tunnel connections pile up while the host is slow to receive their
closes.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tunnels-1/f3` at `crates/farhelm-helm/src/client/CONTRACT.md:192-194,656-659`.

R-ES0QW says “The Mac app's localhost tunnels carry at most 256 connections at once per host, counted by the helm across
its sessions and apart from outbound tunnels (R-8GDN4); one past the cap is closed at once, the app shows nothing, and
only the first on a host connection is logged.” Detail adds “A connection counts from the moment the helm asks the host
for it until its close is queued.” Counting only open sockets would release a slot on cancellation while the close still
waits behind a full writer. More opens could then be admitted with 256 closes still pending. Add the interval to the
summary and include the required host and cap in its logging clause. Current client/tcp_relays.rs:101-121,409-416
retains the permit and :969-997 checks that handoff.

Suggested bucket: other, specification defect only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
