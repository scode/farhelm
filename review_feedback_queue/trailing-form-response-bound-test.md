# Queue bound test misses the larger agent-side part of a maximum form response

Reviewed commit: bfea031de4981811edc7542549eb7e87f08886fb

## TLDR

The test could miss a write budget regression when answering a large form releases a full queue.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l7` at `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:7501`.

Confirmed by comparing crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:7501,7596-7640 with acp.rs:408-422. The
test claims the longest answer but uses one short key, no mapped option values and 1 KiB slack in the viewer budget. The
agent reply can also repeat large keys and mapped values separately bounded by acp/elicitation.rs:1042-1089. A bound
allowing viewer text alone could pass this case. Exercise both budgets together and assert the encoded reply size
premise before testing the step total.

Suggested bucket: other, missing boundary coverage only. No actual overflow established.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
