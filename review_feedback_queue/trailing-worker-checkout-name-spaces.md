# A checkout name containing spaces misclassifies worker contention

Reviewed commit: cb503a63c78740b21674549a997d1c614ff7884c

## TLDR

A checkout name containing spaces misclassifies worker contention.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/f1` at `scripts/test-worker/remote/with-lock.sh:72`.

test-worker.sh:80–89,150 accepts spaces in the basename. with-lock.sh:155 writes the whole name but 71–76 compares only
its first word. The same checkout is reported as another and a different checkout named after the first word appears to
hold its own lock. This changes whether unattended runs flag a fault (.agents/test-worker.md:99–106). Store the identity
separately from display text and test both cases.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
