# Council rounds can pass the repository check after a member changes the supplied decision history

Reviewed commit: 0c960bb87034dff77aa532de86df989a6f719d9b

## TLDR

Other members can read an accidentally edited maintainer ruling, and the chair still gets a successful round.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l16` at `scripts/product-council.ts:214`.

Correcting the shared copy call citation to line 266. The lead is confirmed because scripts/product-council.ts:190–211
explicitly supports an older commit with current reviewed decisions copied over it. A decision added after that commit
is already untracked, and a subsequent review of a tracked decision already marks it modified. Compare the fingerprint
at 213–215,228–230 with the check at 276–284. Changing the contents again leaves HEAD and the porcelain path and status
unchanged. All members use the same copy at 266. Include the bytes of the overlaid records in the comparison and test a
reviewed file that postdates the selected commit.

Suggested bucket: other, incorrect input to maintainer decision tooling if a member edits the shared copy.

Confidence: confirmed by source analysis only.

Possible cover: none

Proposed drop: none
