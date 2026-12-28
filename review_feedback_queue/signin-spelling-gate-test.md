# The sign-in gate test uses one destination twice despite claiming two spellings

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A regression allowing two names for the same machine to prompt simultaneously would pass the test.

## Details

### Source from `ssh/f4`

Change under review: b6bc939b5eb94d65917879e13da845b0612419b0

Location: `crates/farhelm-helm/src/ssh_sign_in/tests.rs:565-595`

crates/farhelm-helm/src/ssh_sign_in/tests.rs:178-193 hardcodes fixture.invalid for both calls at :580 and :595. Only the
attempt target changes. A gate keyed by raw destination instead of expanded control path would still satisfy the
shared-gate checks at :599-628. Pass distinct SSH names whose stand-in reports the same socket. The test does correctly
check the busy message before and after an answer.

Suggested bucket: other, coverage gap. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
