# The failed-sweep test would pass if Restart detached the viewer only after trying to kill the agent

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The new test cannot detect a change that leaves a chat open for input while Restart is already stopping its agent.

## Details

crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:5919–5921 records scope operations only. Lines
5928–5949 wait for Restart to return before checking the detach reason and closed runtime. Moving closure and detachment
to after a failed sweep but before reopening would satisfy all these checks, including the wait labelled “before the
failed sweep”. host_launch/CONTRACT.md:659–666 cites this test for R-J75PP, which requires detachment at close before
stopping. Current direct_agents.rs:4654–4669 orders these correctly. Inspect the original handle's closed state and
removal of the attachment at the first kill callback, or hold the sweep at that boundary and check detachment while
held. Keep the existing check of the delivered reason.

Suggested bucket: other, regression coverage only. Confidence: confirmed by source, no runtime observation.

Possible cover: none

Introduced in 5160d42be4e741ea25b79a2a574d030343777f97.

Trailing review restart/f1.
