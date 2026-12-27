# A forgotten tool can become the current timed action again after all 257 calls finish

Reviewed commit: 97f67fec0b0d81622eb380211ff6b3b0b007f144

## TLDR

When many tools overlap, a finished command can keep counting seconds on the activity line, even during later turns.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l13` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8405`.

Commit `97f67fec0b0d81622eb380211ff6b3b0b007f144` adds the pinned time to a pre-existing stale selection.

Trace 257 small distinct dated starts before any completion.
crates/farhelm-supervisor/src/direct_agent/acp.rs:234,4751-4762 silently removes the oldest running call and :4869-4871
ignores its completion. Even turn cancellation only settles remembered calls at :4982-4992. Additional validation from
acp/tests.rs:3931–3944 explicitly expects no update or turn cancellation for the evicted call. The desktop can keep all
257 (crates/gui/farhelm-gui/src/direct_agent/transcript.rs:169,971). Once the rest finish, :1717-1735 selects the
forgotten call across the current run. view.rs:8405-8409,8446-8449 keeps showing elapsed time on a live turn after six
seconds. R-3WY57 requires the current tool’s time. Carry loss of tracking to viewers, retiring this call without
claiming a measured end, including on replay. Interface comparison with streams-1/l10 narrows the repair. Additional
source check clarifies the different timing consequence. acp.rs:1911–1917 suppresses replay observation times so
streams-1/l10 cannot alone produce the dated timer here. Same eviction at acp.rs:4751–4762, different lifecycle. A
successful load may cancel replay-only calls without a finish time (acp.rs:5046–5061,5071–5081, R-A6JEC). A live
eviction does not establish actual cancellation. Convey lost tracking for the evicted ID at eviction to live and future
viewers and cease treating it as current, preserving unrelated calls. A successful-load sweep alone misses l13. Shared
eviction handling can cover both if it distinguishes those outcomes.

Suggested bucket: other, rare misleading status.

Confidence: confirmed by source for the specified overlap.

Possible cover: supervisor CONTRACT.md:1152-1156 R-2G0T3 specifies silent guard activation for approval matching, not
continued elapsed time or stale current work. crates/farhelm-proto/src/direct_agent/CONTRACT.md:108–110 limits automatic
cancellations to tracked calls but does not address the pinned display.

Proposed drop: none.
