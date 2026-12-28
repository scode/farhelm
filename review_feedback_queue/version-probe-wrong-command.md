# Hosts can pair a failed version check with the wrong SSH command and exit status

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Hosts can pair a failed version check with the wrong SSH command and exit status

## Details

### Source from `host-status/l1`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-helm/src/manager.rs:6369`

The first status-2 dial clones its diagnostics into RefusedDial but leaves them in progress. The second open can fail
before spawning SSH (transport.rs:236-316, e.g. a second Tailscale resolution fails) or hit the shared deadline.
manager.rs:6407-6425 returns before replacing progress.ssh. Lines 5878-5880 and 5911-5918 then reuse the first exit and
overwrite the second failure detail. Follow those branches for R-6E396 and R-H3RQE. Move the first evidence with take(),
restoring it only at 6633 for a successful matching probe.

Suggested bucket: other, diagnostic or test accuracy only. Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
