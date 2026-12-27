# Spawn retry summary still promises the child when the kept session replays an error

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

A reader could treat a failed spawn as successful just because a session exists.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/f4` at `CONTRACT/agent-cli-core.md:46–47`.

The new R-ZEPEX detail at 318–320 reverses the summary for a failed create that kept a session. The generic exceptions
pointer does not identify that case. At crates/farhelm-supervisor/src/service/core.rs:17183–17203,11217–11219 a stored
failure replays even though the session exists. Align the summary with R-MPB3Y in
CONTRACT/agent-cli-approvals.md:163–165 by naming the recorded refusal outcome.

Suggested bucket: other, contract clarity

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
