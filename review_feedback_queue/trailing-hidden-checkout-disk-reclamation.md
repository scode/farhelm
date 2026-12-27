# Hidden checkouts escape disk reclamation and can force unnecessary cold builds or refusals

Reviewed commit: cb503a63c78740b21674549a997d1c614ff7884c

## TLDR

Hidden checkouts escape disk reclamation and can force unnecessary cold builds or refusals.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l12` at `scripts/test-worker/remote/env.sh:90`.

scripts/test-worker/test-worker.sh:80–89,150 accepts dot-prefixed basenames. The sibling glob in env.sh:90 excludes them
under normal Bash defaults, so 118–134 can delete the active tree's build output and still refuse with idle space
available. Include hidden children via find or scoped dotglob and cover a dot-prefixed sibling in the disk tests. Space
handling tracked separately.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
