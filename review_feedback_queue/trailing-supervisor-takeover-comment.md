# Supervisor comment repeats the helm’s take-over cleanup guarantee across module boundaries

Reviewed commit: da85be032568e5f4e79ceea0965985ac3d1d6746

## TLDR

No runtime impact. A supervisor comment duplicates a guarantee maintained by the helm.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-2/f1` at `crates/farhelm-supervisor/src/service/credential_files.rs:58`.

crates/farhelm-supervisor/src/service/credential_files.rs:55-59 restates when a new owner drops stamps and how long
local removals retry, both governed by crates/farhelm-helm/src/credentials/CONTRACT.md:385-398 R-VFXDK. Compare with
.agents/spec-compliance-review.md, Comment scope. Keep the local consequence for the fence and cite R-VFXDK in place of
duplicating the external guarantee.

Suggested bucket: other, documentation contract only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
