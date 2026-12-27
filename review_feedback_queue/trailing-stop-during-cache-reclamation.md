# Stopping a build during early cleanup can still erase idle checkouts’ build caches

Reviewed commit: cb503a63c78740b21674549a997d1c614ff7884c

## TLDR

Stopping a build during early cleanup can still erase idle checkouts’ build caches.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/f5` at `scripts/test-worker/remote/env.sh:109`.

run-gui.sh:10–24 and run-rust.sh:9–20 trap TERM by setting cancelled and call keep_disk_free directly.
run-workload.py:67–75 sends TERM once before its grace period. If it arrives during the incremental cleanup at
env.sh:109, the shell survives and 113–116 starts sibling reclamation despite cancellation. Likewise the loop at 72–88
can continue if the signal arrives between deletion subshells. The break handles only a signalled subshell.
test-test-worker.py:206–215,311–316 deliberately skips incremental rm and signals only the deletion subshell. Check
cancellation before entering reclamation and before each new removal, and cover an earlier Stop.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
