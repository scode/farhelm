# The settings writer can miss a records branch rollback before readback

Reviewed commit: 76b190f41559a798f6f27997409949687dcd7157

## TLDR

The settings writer can miss a records branch rollback before readback.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l4` at `xtask/src/records/clone.rs:369`.

Narrowed after synthesis. This affects the writer’s shared clone. It prints the fetched overview on successful readback,
so the old values are visible but there is no rollback warning. Lines 251–295,349–369 check local refs/heads/main, left
at the pre-edit tip on acceptance. A rollback to that tip before mod.rs:332–338, or deletion after the first push to an
empty repo, passes this check. An agent using this clone can read unpaused defaults. Other clones that already fetched
the pause would refuse. xtask/tests/records.rs:2775–2789 reads before deletion, masking this interval. Advance MAIN on
accepted push as at clone.rs:645ff and cover rollback before readback.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
