# Hand-edited settings can authorize more than 32 paid workers per agent

Reviewed commit: 76b190f41559a798f6f27997409949687dcd7157

## TLDR

Hand-edited settings can authorize more than 32 paid workers per agent.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tools-1/l6` at `xtask/src/records/settings.rs:90`.

Correcting source locations. Lines 55–57 and 181–185 cap CLI assignments, but Partial.boats at 90 accepts any u32.
Settings::parse at 264–273 only deserializes, over at 235–242 passes it through and render at 249–251 retains it on
unrelated writes. An extra digit during manual repair (.agents/agent-records.md:141–145) survives. Validate the cap at
deserialization and cover over-limit TOML alongside CLI tests. No spending observed.

Suggested bucket: other, maintainer tooling only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
