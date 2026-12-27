# A fully cached release still shows “Downloading Farhelm” during local verification and staging

Reviewed commit: 4b0209cc68b365bec6f477562ec36e049f915c1c

## TLDR

A user setting up another host offline can see a download reported even when Farhelm uses only local files.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l7` at `crates/farhelm-helm/src/provisioning/service.rs:4129–4138`.

Source only. service.rs:4129–4138 sets the message from the source type before requesting a path.
release_payloads.rs:805–823 always answers true and can return a cached binary without reaching the download at 834. The
message lasts through local staging too. GUI hosts/progress.rs:670–675 displays it in an open row. R-CTVMY intends the
message to identify network transfer. Drive the wording from actual download activity, keeping the step running without
that text for local work. Check a warm cache, which the held-source test cannot distinguish.

Suggested bucket: other, misleading progress only.

Confidence: confirmed publication, visibility depends on timing.

Possible cover: R-CTVMY excludes staged directories and does not address cache hits.

Proposed drop: none.
