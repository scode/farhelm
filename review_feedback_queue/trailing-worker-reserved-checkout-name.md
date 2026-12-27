# A checkout named run.lock or run.holder can prevent all SSH worker runs

Reviewed commit: cb503a63c78740b21674549a997d1c614ff7884c

## TLDR

A checkout named run.lock or run.holder can prevent all SSH worker runs.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l11` at `scripts/test-worker/remote/with-lock.sh:69`.

scripts/test-worker/test-worker.sh:82–89,150–151,184 stages each basename as a directory under the worker root,
rejecting neither name. If staged first, the directory blocks every admission at with-lock.sh:69 or 80, even for other
checkouts. If a lock file already exists, that checkout cannot stage. Separate checkout and worker metadata namespaces
or reserve those names before staging and diagnose legacy directories. Verify both arrival orders in driver tests.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
