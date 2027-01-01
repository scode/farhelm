# The bounded history test can pass with the newest retraction pointing to the wrong reply

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After a long conversation the test could miss Claude withdrawing the wrong answer or leaving the newest one on screen.

## Details

Review report adapter-2/f2 on 288c654926840e7d113f99730b0bad5c0d61d2aa

Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:1408-1410 (R-PS4ZX) bounds the completed block window and
:3120-3123 (R-ZE9PQ) requires withdrawal by SDK event ID. claude/replies.rs:471-490 explicitly claims to cover the
newest retraction target. After overflow it checks counts and the first and last item numbers. Validation at :66-91
checks UUID syntax and item uniqueness only. Swapping the two most recent valid UUID associations at eviction would
preserve all those assertions, yet :316-321 would withdraw the wrong row. The separate fallback test at :432-469 never
fills the window. Capture the last emitted item ID and retract its SDK UUID after the first eviction, asserting exactly
one empty replacement for that item. Check the evicted UUID produces no withdrawal.

Suggested bucket: other, coverage gap in a changed test, no production mapping failure established.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
