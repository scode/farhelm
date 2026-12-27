# The disabled Rebuild test clears the retained failure before exercising the promised retry

Reviewed commit: b5fa03431eaa084e049e4b9de934fc372d3f70c8

## TLDR

The test can pass if users cannot retry a failed first image build after the container host recovers.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l27` at `crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs:664-669,731-789`.

Commit `b5fa03431eaa084e049e4b9de934fc372d3f70c8` (revised test and claim, retaining an earlier coverage gap).

The test starts with package installation failed and a separate host refusal. At :731-749 it switches to an unsupported
base before clearing the refusal. At :770-784 it replaces the place with ready-only fixtures, which reset reason to null
(:342-356). Only then does it restore the supported base and press Rebuild. A button that stayed disabled for a
non-ready image with a retained build failure would pass. The nearby changed-image case at :636-644 has a ready previous
image. Keep the initial base and failure and clear only unavailable_reason in a separate assertion, then check the
button sends the expected request. R-7Y32C and R-S3PE0 govern the action. Production eligibility at
settings/recipes/places.rs:329 already separates the two reasons.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source, no execution.

Possible cover: none.

Proposed drop: none
