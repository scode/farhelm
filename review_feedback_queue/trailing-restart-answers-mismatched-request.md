# Restart can answer a mismatched permission request before reporting that nothing was sent

Reviewed commit: 293cfbabe701594c58ffea5b3f841ba9c86cec8f

## TLDR

A request explicitly naming another conversation can be answered while Restart waits for confirmation. The subsequent
error says nothing went to that conversation.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l2` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4042`.

Additional caller verification confirms the answer path. In
crates/farhelm-supervisor/src/direct_agent/acp.rs:1177,2065-2095,2150-2174 the requested ID is in the launch plan but
the current ID stays unset until 2300. Lines 4042-4064 require both IDs to detect mismatch and block load but allow
resume. Updates also pass at 5315-5325.
crates/gui/farhelm-gui/src/direct_agent/view.rs:8510-8527,4544-4560,4479-4503,4403-4419 shows and answers by rendered
request and choice, with no ready-phase requirement. In the supervisor direct_agent/runtime.rs:1551-1597 passes that
input to acp.rs:5438-5462,5499-5504 which sends the selection. Even if unanswered, failure at 2286-2298,1864,3599-3607
sends cancellation despite the diagnostic. Trace an incoming request naming a different conversation before the
mismatched resume response. Synthesis confirms acp/tests.rs:286-295,752ff counts replies as well as methods, but
supplies no intervening request. R-BWGME at direct_agent/CONTRACT.md:1730-1732 expressly requires immediate cancellation
with a warning for requests naming another conversation. Compare explicit incoming IDs against the planned target
throughout named opening and narrow the error to prompts and setup.

Suggested bucket: high for answering in a different conversation and a misleading failure message. No demonstrated loss
of user work.

Confidence: confirmed by source for that message order, no real agent known to send it.

Possible cover: R-A6JEC, R-H4XZZ, R-BWGME. Admission predates the new guarantee and diagnostic.

Proposed drop: none
