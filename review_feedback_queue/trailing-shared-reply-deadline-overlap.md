# The shared reply deadline documentation duplicates the container-specific late outcome contract

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The shared reply deadline documentation duplicates the container-specific late outcome contract.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/f3` at `crates/farhelm-helm/src/sessions.rs:3928-3930`.

The new text on the shared deadline specifies that a late success schedules a check and a refusal reaches only the log,
which is owned by R-A7P8K in crates/farhelm-helm/src/environment/CONTRACT.md:1202-1203. Compare the two passages. The
shared helper only keeps the task alive and logs its late failure (sessions.rs:4008-4012,4060-4068). Cite R-A7P8K for
the caller's outcome and keep the helper's local responsibility here per the requested comment scope check.

Suggested bucket: other, duplicated cross-module contract with no separate runtime failure.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
