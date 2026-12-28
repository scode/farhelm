# The module removing session markers omits the teardown rule it now implements

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Review routing can miss the desktop supervisor exception when changing how children inherit the session.

## Details

### Source from `desktop/f2`

Change under review: 9807e49a8ed1de196e8527f690cc85e99aeb19c1

Location: `crates/farhelm-supervisor/src/launch/CONTRACT.md:6`

Resolving the other half of l5. CONTRACT/process-cleanup.md:140-143 R-TC54G explicitly relies on the lack of a session
marker. crates/farhelm-desktop/src/lib.rs:1480 delegates this to crates/farhelm-supervisor/src/launch.rs:2605-2614. The
module owns this code at launch/CONTRACT.md:9 but pins only R-CEY1Z from that part. Add R-TC54G to implements_rules as
in crates/farhelm-desktop/CONTRACT.md:4. See .agents/spec-compliance-review.md, Manifest honesty.

Suggested bucket: other, routing only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
