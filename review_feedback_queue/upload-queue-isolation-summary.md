# The upload queue summary omits the requirement to end only the offending transfer

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future change could disconnect unrelated terminals on a single failed upload while still following the short spec. The
present implementation isolates the failure.

## Details

### Source from `uploads/l2`

Change under review: b5d0e64386c7e21b105004acfb8845b9833a8ced

Location: `crates/farhelm-supervisor/src/service/INTERNALS.md:30,81-87`

R-00NAE in crates/farhelm-supervisor/src/service/INTERNALS.md:30 says only to bound the queue by bytes. Closing the
entire shared connection when the next chunk exceeds that bound would obey this and R-PG6P2 without waiting for disk,
yet violate “Data beyond the window ends that upload alone” at lines 83–84. R-YQ1ZW in
crates/farhelm-proto/CONTRACT.md:141-142 sets the limit, not that consequence. Compare the local failure in
crates/farhelm-supervisor/src/service/uploads.rs:245-247,298-306,2526-2560. Add the transfer-only consequence to the
summary, preserving the detail. This is the concrete summary-only decision check in .agents/spec-compliance-review.md,
Checks beyond the verdicts.

Suggested bucket: other, specification gap only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

Synthesis citation clarification. Summary “An upload's receiving queue is bounded by bytes, one credit window, never by
a number of frames.” Detail “Data beyond the window ends that upload alone, and the connection's reader never waits for
the disk (R-PG6P2).” The former leaves the failure scope unspecified.
