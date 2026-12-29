# Runtime test claiming both orders of completion and reply never delivers completion second

Reviewed commit: 88d4fd3346988017f7e2ef337539e8392c5fb834

## TLDR

The test cannot detect a queued message getting stuck when the steer answer comes before the turn finishes.

## Details

Review codex-5/f4 at 88d4fd3346988017f7e2ef337539e8392c5fb834

crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:158-165 claims both orders. Lines 189-248 submit the held
steer, emit completion and reject the released queued start only for early_end. In the other branch there is no
completion at all and 273-282 checks later is still waiting. Keep that intermediate check, then deliver completion and
verify release and refusal routing across takeover in this order too. Scope clarification after comparing the driver
test. crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:506-653 does exercise both orders and checks write
counts and IDs. It has no viewer takeover, private return or runtime settlement. The gap is specific to the runtime
test's claim.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
