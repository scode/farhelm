# Tool omission replay test supplies an event that snapshots cannot contain

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The test could pass even if reconnecting brought duplicate question rows back.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l6` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2160`.

Confirmed the test gap. crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2112-2118 adds QuestionRequested.
Lines 2148-2179 pass it to replayed at 2017-2021 unchanged, bypassing
crates/farhelm-proto/src/direct_agent/CONTRACT.md:238-239. The early finish also precedes the request, although R-FW5K0
only links running calls. Current transcript.rs:1474-1486 correctly uses resolution alone. A regression depending on the
live request could still pass. Exclude live-only events from replay and put early finish between request and resolution.

Suggested bucket: other, test coverage only.

Confidence: confirmed.

Possible cover: none

Proposed drop: none

### Related checks

questions-3/c2 (crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:2160). Not highest. Independent issue outside
questions-3 mandatory files, no separate report here. Confirmed questions-4/l6 at :2112-2118,2148-2179 against
crates/farhelm-proto/src/direct_agent/CONTRACT.md:238-239, R-6A50T forbids QuestionRequested in snapshot transcripts.
This is not an issue with the actual attach snapshots used in crates/farhelm/tests/e2e/direct_agents.rs:322-329.
