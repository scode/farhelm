# The early wake failure test can pass even if the launcher forgets a failure before Resume replies

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The early wake failure test can pass even if the launcher forgets a failure before Resume replies

## Details

### Source from `host-status/f3`

Change under review: f28fc5fa52c639d65f0e937f8268fcc930788157

Location: `crates/gui/farhelm-gui/src/launcher/wake_tests.rs:936-952`

The test leaves the version mismatch as the latest state. Even if launch/wake_state.rs:222-229 stopped retaining
unavailable observations while Asking, launch/wake.rs:227-229,296-327 would observe the same mismatch afresh on reply.
To check the stated “nor forgotten” property, push Connecting for the same installation after the mismatch before
answering Resume. R-6J06Y requires failure even if an update starts to clear the mismatch. This is distinct from l4,
which concerns present-tense wording after full recovery.

Suggested bucket: other, diagnostic or test accuracy in a narrow case. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
