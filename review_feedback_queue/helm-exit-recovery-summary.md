# The helm failure summary leaves out session survival, recovery and cause

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The short rule allows an alert saying only that Farhelm stopped, leaving users unsure whether their sessions survived or
what to do.

## Details

### Source from `desktop/f7`

Change under review: b6c41449827bbebfcef5c5439b407328545bb07d

Location: `crates/farhelm-desktop/INTERNALS.md:20-21`

R-CK10S at crates/farhelm-desktop/INTERNALS.md:119-123 also requires the message to explain session survival, reopening
and the cause. The title plus a generic stopped message satisfies lines 20-21 yet fails
crates/farhelm-desktop/src/lib.rs:2575-2600. Include these obligations in the summary, scoped to unexpected exit after
readiness as in lib.rs:735-774,1942-1954.

Suggested bucket: other, spec only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none.
