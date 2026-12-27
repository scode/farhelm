# An interrupted answer save can prevent the council from resuming a round

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

An interrupted answer save can prevent the council from resuming a round.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l1` at `scripts/product-council.ts:270`.

Confirmed the replay failure. Lines 267–270 save a valid .reply, session ID, then write directly to the .md completion
marker. An interruption after creation but before full write leaves a file that 249–252 or 260 reparses outside the
retry path, throwing on missing questions at 75–76 on every rerun. Compare with atomic tree publication at 222–229.
Publish the marker by same-directory temporary file and rename, and recover existing incomplete markers from validated
replies.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
