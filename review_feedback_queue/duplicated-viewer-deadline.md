# Supervisor comments duplicate the client’s timeout, which already required a cross-module correction

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The viewer’s timeout is copied into host code. A future client adjustment can leave the host’s explanation of when
terminals retry wrong.

## Details

### Source from `uploads/f2`

Change under review: affb38f03c349c480c803ca7df43947733b6c058

Location: `crates/farhelm-supervisor/src/service/grid_stream.rs:213-217`

crates/farhelm-supervisor/src/service/grid_stream.rs:213-217 says “A viewer gives an attempt up after 30 seconds without
a first message” and names the client field. Its test at grid_stream/tests.rs:460-465 repeats this.
crates/farhelm-helm-client/CONTRACT.md:183-191 R-FCWQN owns that number. The diff corrected copies of the old
five-second guarantee. Under .agents/spec-compliance-review.md, Checks beyond the verdicts, Comment scope, cite R-FCWQN
and explain only the local reason the two waits need headroom. Keep the local three- and one-second constraints in
R-M37BD.

Suggested bucket: other, cross-module contract duplication, no current runtime failure.

Confidence: confirmed by source.

Possible cover: related test change in l3

Proposed drop: none
