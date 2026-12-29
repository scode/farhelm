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
