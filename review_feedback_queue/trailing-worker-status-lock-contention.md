# A concurrent status check can force a cold build or a false disk refusal on the SSH worker

Reviewed commit: cb503a63c78740b21674549a997d1c614ff7884c

## TLDR

Checking an idle checkout’s status can briefly make its cache look busy. A different checkout can then discard all its
own compiled dependencies and still refuse to run.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l15` at `scripts/test-worker/remote/env.sh:78`.

scripts/test-worker/remote/status.sh:6 holds an exclusive checkout lock while running true. If
scripts/test-worker/remote/env.sh:73–85 probes during that hold, it skips that tree permanently for this run. With 35 GB
free after incremental cleanup, 10 GB of current dependencies and one 40 GB idle cache, lines 113–134 delete the 10 GB
and report other workloads filling the disk even after status exits. The idle cache would have given 75 GB. Compare
scripts/test-worker/test-test-worker.py:288–309, which distinguishes idle trees from running builds but models only
persistent locks. Give checkout probes a short bounded wait like the run lock at
scripts/test-worker/remote/with-lock.sh:65–70, still skipping persistent holders.

Suggested bucket: other, a narrow timing window affecting maintainer build availability.

Confidence: confirmed from source only.

Possible cover: none

Proposed drop: none
