# The startup wait summary omits the last probe error and early child exit

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A startup implementation following the short rule could wait out a dead supervisor or discard the only explanation for a
timeout.

## Details

### Source from `desktop/f6`

Change under review: fb611058068bf6f52793574778368325331bacc3

Location: `crates/farhelm-desktop/INTERNALS.md:51-52`

R-CDH7S at crates/farhelm-desktop/INTERNALS.md:229-235 requires reporting the last failed probe and ending on child
exit. A loop waiting the full interval then returning only a timeout meets lines 51-52 but violates both. Clarify that
the last probe error applies to timeout, that exit takes precedence and ends the wait after the current probe, in both
summary and detail. See crates/farhelm-desktop/src/lib.rs:1663-1682,3753-3793,3955-4012.

Suggested bucket: other, spec only. Confidence: confirmed by source.

Possible cover: R-WEQAE describes exit reporting but not when waiting ends.

Proposed drop: none.
