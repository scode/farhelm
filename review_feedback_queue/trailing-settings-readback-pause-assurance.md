# A failed settings readback can incorrectly assure the maintainer that agents are paused

Reviewed commit: 76b190f41559a798f6f27997409949687dcd7157

## TLDR

A failed settings readback can incorrectly assure the maintainer that agents are paused.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l7` at `xtask/src/records/mod.rs:336`.

Confirmed by combining two cases covered separately in xtask/tests/records.rs (readback failure and lost reply with a
newer write). clone.rs:352–355 returns true if the requested commit is an ancestor, even when the fetched head already
unpaused everyone. mod.rs:332–337 reports 'the settings are as you asked' if the next fetch or parse fails. Report that
the change landed but current values are unknown. Cover both cases together and revise the assertion requiring
present-tense certainty.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
