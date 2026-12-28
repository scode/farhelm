# The fast-forward summary still permits the exact unsigned-merge failure fixed by #6327

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The short rule omits the exception that lets a checkout start when Git normally refuses unsigned merges. The shipped
code handles it.

## Details

### Source from `checkouts/f2`

Change under review: 33daee659103b62b12e4fc08ec09533c5e0714c8.

Location: `crates/farhelm-supervisor/src/checkouts/INTERNALS.md:99`

R-N5ZT0 at crates/farhelm-supervisor/src/checkouts/INTERNALS.md:99–100 only requires a fast-forward in the destination.
The former plain merge --ff-only satisfied those words but fails after moving the files when merge.verifySignatures is
true and the upstream tip is unsigned. The detail at :457–466 newly requires ignoring that setting for this clone step.
Compare spare_take.rs:223–231 and the negative control in launch.rs:7610–7660. Add the exception to the summary so a
summary-only implementation preserves the behavior. History already records the decision.

Suggested bucket: other, contract regression risk only.

Confidence: confirmed from text and test source, no execution.

Possible cover: spec-lore/crates/farhelm-supervisor/src/checkouts/HISTORY.md:14–18 confirms the exception.

Proposed drop: none. Adding the exact rule comparison. Summary “After the move, the shim fast-forwards in the final
folder, then runs the post-clone command and publishes Ready.” Detail “A user's `merge.verifySignatures` setting is
therefore not applied to this step.”
