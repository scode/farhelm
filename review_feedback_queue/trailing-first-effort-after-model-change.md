# The first offered effort can still be mistaken for the active effort after a model change

Reviewed commit: b2bb295ce6f91b8c348b1a6cff4de8fcc05a3beb

## TLDR

A launch or Restart can skip sending the chosen effort and show it as active when the agent only listed it first. A
`/clear` no longer does this, except one that a Farhelm from before checkpoint format 20 had already switched.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l9` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:3941`.

Source only. #6250 promises to send effort unless the model answer shows it already set. In
crates/farhelm-supervisor/src/direct_agent/acp.rs:3845-3862,6687-6707 only the requested model gets its missing current
value filled explicitly. For an effort list with missing or null currentValue, 6651-6656 substitutes its first choice.
At 2764-2769 the list clears the pending effort's unknown flag. Lines 3932-3951 only reinstate doubt on bare answers or
refusal. Both carried_choice (6981) and launch_choice (7006,7040) then skip that first choice as current. Compare the
same model reply with and without an explicit current effort in the launch and Restart tests. Keep effort unknown unless
the raw answer actually states the matching active effort.

Suggested bucket: other for silent setting mismatch with incomplete option reports.

Confidence: confirmed skip by source, actual mismatch depends on agent state.

Possible cover: R-A6JEC CONTRACT.md:1373-1387 refers to reporting options and inferring acceptance of a requested value.
The request answered here changed the model only. No effort request has gone out and no rule accepts assuming the first
effort is active. Incomplete fix of preexisting behavior.

Proposed drop: none
