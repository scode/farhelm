# A connection timeout drops the new key advice after an inconclusive sandbox lookup

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When the saved key cannot see a sandbox and connecting hangs, Hosts can show only a timeout, leaving out the advice to
restore a working key or delete the host.

## Details

### Source from `key-storage/l13`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/manager.rs:6140-6153`

CONTRACT/tensorlake-hosts.md:47-52 R-BPR6W now requires the remedy on failed connections. Under
crates/farhelm-helm/src/, tensorlake/hosts.rs:248-255,311-319 supplies it on an unknown-key 404. manager.rs:6140-6153
appends it only after dial returns Failed. If the transport opens and the supervisor never answers, the 20-second outer
timeout (192-209,5867-5881) drops that future. AttemptProgress at 4671-4690,4713-4729 retains the stage and SSH evidence
but no provider reason. Repeated stalls can leave only this diagnosis after the last retry. Retain the unanswered reason
outside the timed future and attach it to a failed timeout too. Compare the immediate transport refusal at 19652-19694
with the deadline coverage at 11483-11584. Follow-up confirmed publication of the final failed attempt as last_error in
manager.rs:5487 and display in crates/gui/farhelm-gui/src/hosts/identity/phase.rs:509-513. The silent hello test uses
ordinary SSH, exercising the shared deadline only.

Suggested bucket: other, incomplete recovery guidance when the fallback dial stalls. Confidence: confirmed by source,
conditional on a timeout.

Possible cover: R-Z8CBT covers the older generic unanswered-check case. The commit newly routes unknown-key 404s through
the same fallback.

Proposed drop: none
