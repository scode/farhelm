# The SSH deadline rule summary omits which failure to show when the version check succeeds

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Someone following the summary alone could show a successful version check as the command that failed.

## Details

### Source from `host-status/f1`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-helm/src/client/CONTRACT.md:102-105`

R-6E396 at 102-105 says only to learn the version and never claim tunnels. In the concrete matching-wrapper case in
manager.rs:9405-9414, closing the probe but returning a generic error with the probe's command satisfies that summary
and violates client/CONTRACT.md:325-329, which requires reporting the first failure. Compare manager.rs:6632-6634. Name
the status-2 case and say to report the probe refusal or failure, restoring the original failure on a match, or point
explicitly to that decision in detail. The implementation already restores the matching case. This concerns the spec
independently of l1's failing probe.

Suggested bucket: other, specification coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
