# Claude integration proof checks for a positive estimate but cannot establish its freshness or effective window

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A stale or incorrectly scaled context percentage after Compact can pass the isolated test before and after Clear.

## Details

scripts/claude-host-proof/README.md:19-22 calls for a reading against the effective window.
crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:15559-15562 accepts any ClaudeEstimate with positive used
count, without comparing size or sample to the SDK response required by R-KJKNC.
scripts/claude-host-proof/messages.ts:175-205 validates history markers separately. Compare the snapshot pair with the
real summary for that phase using a test-only observer.
crates/farhelm-supervisor/src/direct_agent/claude-v3.test.mjs:40,352 and claude/compact.rs:870-882 do check exact pairs
with mocks, so the gap is limited to the integrated real SDK proof. No product failure observed or inferred.

Suggested bucket: other, test evidence only. Confidence: confirmed.

Possible cover: separate mocked tests above

Introduced in 554f636f44b8e01f65f745d1cb69110903e833b0.

Trailing review waiting/f1.
