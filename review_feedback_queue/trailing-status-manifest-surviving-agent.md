# The status manifest misses the rule that makes a surviving agent count as ended

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

Future changes to how leftover agents are shown can miss the code that decides when the app treats them as ended.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l9` at `crates/farhelm-supervisor/src/service/status/CONTRACT.md:5`.

CONTRACT/process-cleanup.md:63–64 R-M5PQW governs this decision. The edited status contract at lines 52–54 and 205–206
explicitly applies it. service/status.rs:426–432 emits agent_ended when no runtime and no host remain without requiring
process death. The manifest at lines 4–5 declares neither process-cleanup nor R-M5PQW, so add the specific
implements_rules entry. Check routing of the status module alone.

Suggested bucket: other, review routing gap

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
