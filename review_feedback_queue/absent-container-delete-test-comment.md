# The new container ordering test incorrectly says deleting an already absent container can only fail

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The test describes the wrong result for someone retrying cleanup of a container that is already gone.

## Details

### Source from `host-check/f4`

Change under review: f6b4f79409a7e1eea4388d34ad9bdb51fee6a38b

Location: `crates/gui/farhelm-gui/src/settings/containers_tests.rs:1126`

crates/gui/farhelm-gui/src/settings/containers_tests.rs:1125-1130 says a stale Delete can only fail.
crates/farhelm-helm/src/environment/podman.rs:1008-1010 returns success on absence and :1334-1338 returns JSON success.
The assertions at :1142-1159 correctly check disappearance. Explain the stale action without predicting refusal.

Suggested bucket: other, incorrect functional claim in test rationale

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
