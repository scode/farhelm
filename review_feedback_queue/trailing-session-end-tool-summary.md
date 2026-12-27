# The stream rule summary omits cancellation of tracked tools when a session ends outside a turn

Reviewed commit: 24808aca5a6c7ef4d72c7325f0fc7057aa34b872

## TLDR

A reader implementing the stream from the summary alone can leave a step looking busy after its agent exits. The current
implementation handles that case.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/f1` at `crates/farhelm-proto/src/direct_agent/CONTRACT.md:108`.

R-MG4R6 in crates/farhelm-proto/src/direct_agent/CONTRACT.md lists event vocabulary and timing in Summary but adds the
obligation at lines 108-110 only. A call started between turns gets no turn end, so a driver that observes every timing
rule yet cancels calls only at turn end misses precisely the case covered by
a_call_started_between_turns_ends_with_the_run. Correcting line numbers and supplying the comparison. Summary 33-37 says
“Optional reply, tool, permission, question and turn-finish times are live observations only (Unix ms, omissions in
detail). Timing never identifies an approval or a question.” Detail adds “The agent's end and a failed or lost session
cancel every running tool the supervisor still tracks (R-2G0T3), with or without an open turn.” Include the cancellation
obligation and discarded replay exception in the summary. Source and contract analysis only.

Suggested bucket: other, spec maintenance with a concrete missed lifecycle case, no observed runtime failure.

Confidence: confirmed.

Possible cover: .agents/spec-compliance-review.md, Checks beyond the verdicts, Spec edits.

Proposed drop: none
