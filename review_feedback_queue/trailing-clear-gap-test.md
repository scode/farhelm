# The gap test cannot tell whether a cut line reached the driver

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

The recovery test can pass even if part of a cut-off message reaches the agent protocol reader.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l35`, log line 113, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1105-1145`

TLDR: The test would still pass if an interrupted reply started appearing as a spurious protocol warning after
reconnect.

Details: The test says a cut line “must still never reach the driver” yet checks only that the conversation stays s1
before switching to s2 on the next complete answer. acp.rs:2014-2025 rejects the incomplete line as noise even if passed
through, preserving the outstanding request.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1765-1805 still
checks only conversation IDs. runtime.rs:230-241 is meant to filter that fragment, but acp.rs:2194-2212 would emit a
warning and return without resolving the request if the filter stopped doing so. .agents/test-authoring.md:16-17
requires “an observable that distinguishes the competing mechanisms”.

Check fresh events or the noise count immediately after the fragment, before the valid reply resets the transcript.

R-2G0T3 supervisor direct_agent/CONTRACT.md:375-377,391 cites this test for whole messages, whose positive case still
works.

Bucket other, confidence confirmed by source. Test coverage only, no claim of a current driver warning on this input.

possible_cover none. proposed_drop false.
