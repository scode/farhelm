# A malformed tool or child ID can close the Claude conversation when the adapter repeats it in a refusal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Claude can lose the whole exchange and unrelated pending decisions when Farhelm should decline just one malformed
request.

## Details

Review report permissions-1/l5 on 7191f1fa465ff2eb5de95cab42bba9443b5492ae (adapter group, conflicts with the contract
added by 5086bea8fbf225796488ee11e08d83fecbd97aea).

Under crates/farhelm-supervisor/src/direct_agent/, claude-v2.mjs:380-399 handles encoding and size failures but copies
toolUseID and agentID verbatim into the refusal. If either string itself cannot be encoded or exceeds the line limit,
the same check at :67-93 throws again. The catch calls fail, which closes the Query and denies every callback (:36-58).
Same at claude-v1.mjs:379-385. Compare R-2G0T3 at CONTRACT.md:1699-1704. Unlike an ambiguous SDK requestId, a bad tool
or child ID need not invalidate other callbacks. The supervisor does not consume those identifiers
(claude/mod.rs:410-413) and both are optional (claude/wire.rs:199-205). Emit a reason-only refusal when they cannot be
represented. Existing limits fixtures vary the input while keeping identifiers valid.

Suggested bucket: other, malformed SDK data only.

Confidence: confirmed by source for that callback shape. Frequency from the real SDK unknown.

Possible cover: Discovery pass 1 supersedes the overlap assessment at synthesis. Adapter-1/f4 now confirms and
duplicates this record. Consolidate as one issue. Clarification after checking claude-v2.mjs:341-399 again. The failing
identifier is toolUseID or agentID. The refusal omits requestId and a live requestId collision intentionally ends the
exchange.

Proposed drop: none.

### adapter-1/f4

Claude can lose the whole exchange and unrelated pending decisions when Farhelm should decline just one malformed
request.

Review report adapter-1/f4 on 7191f1fa465ff2eb5de95cab42bba9443b5492ae (adapter group, conflicts with the contract added
by 5086bea8fbf225796488ee11e08d83fecbd97aea).

Under crates/farhelm-supervisor/src/direct_agent/, claude-v2.mjs:380-399 handles encoding and size failures but copies
toolUseID and agentID verbatim into the refusal. If either string itself cannot be encoded or exceeds the line limit,
the same check at :67-93 throws again. The catch calls fail, which closes the Query and denies every callback (:36-58).
Same at claude-v1.mjs:379-385. Compare R-2G0T3 at CONTRACT.md:1699-1704. Unlike an ambiguous SDK requestId, a bad tool
or child ID need not invalidate other callbacks. The supervisor does not consume those identifiers
(claude/mod.rs:410-413) and both are optional (claude/wire.rs:199-205). Emit a reason-only refusal when they cannot be
represented. Existing limits fixtures vary the input while keeping identifiers valid.

Suggested bucket: other, malformed SDK data only.

Confidence: confirmed by source for that callback shape. Frequency from the real SDK unknown.

Possible cover: Duplicate of permissions-1/l5, confirmed by reviewing the adapter encoding fallback against R-2G0T3.
Coordinate as one issue. Removed the pre-cross-check duplicate count because this record now exists. Clarification after
checking claude-v2.mjs:341-399 again. The failing identifier is toolUseID or agentID. The refusal omits requestId and a
live requestId collision intentionally ends the exchange.

Proposed drop: none.
