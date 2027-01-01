# Codex drift can pass on a reply that was corrected or withdrawn

Reviewed commit: ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

## TLDR

The live check can report successful steering and recall when the final answer no longer contains the label.

## Details

Review codex-13/l3 at ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

Compare both finish calls in codex_direct.rs:120-141 with acp_base.rs:439-457. finish appends every AssistantTextDelta
and never honors replace or item_id. Codex emits replacement and empty withdrawal deltas
(crates/farhelm-supervisor/src/direct_agent/codex/projection.rs:65,604 and projection/tests.rs:45-87, R-Z2PG9). Once a
preview contains the label even an empty replacement leaves it in the string tested at EndTurn. Fold by item ID,
applying replacements, then check surviving assistant text. Synthesis correction: the two call sites are
codex_direct.rs:120 and :134. In addition to ignoring replacement, acp_base.rs:455-457 accepts a longer token containing
the expected label. Compare the terminal drift negative assertions in drift/mod.rs:2349-2354. Check the completed
surviving answer against the requested label with token boundaries rather than searching accumulated raw deltas.

Suggested bucket: other, maintainer test false positive. Confidence: confirmed by source only.

Possible coverage: none

## Review through e9b79ca5 (launch-4/l6)

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

The live test can report successful recall even when the answer the user sees no longer contains the remembered label.

Review report launch-4/l6 on 8527a2781a05e0e8258fa0dd3812f9b3b3b75ce6

crates/farhelm/tests/e2e/real_agent_capture/drift/claude_direct.rs:342-344,394-397 uses
crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:443-461 for both turns. It appends every delta after
TurnStarted and checks contains at EndTurn. crates/farhelm-supervisor/src/direct_agent/claude/replies.rs:262-340 emits
replacements for completed blocks and empty replacements for withdrawals. See :420-426,466 and R-5B6V2. Trace a preview
containing the label followed by a different final replacement and a normal turn finish. The preview remains in the test
string. Apply replacements by item ID and revision and check only surviving text.

Suggested bucket: other, maintainer drift coverage only.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
