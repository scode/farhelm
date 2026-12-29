# Pending-change ordering test passes even if viewers never get the turn end

Reviewed commit: 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

## TLDR

The regression test can miss a missing turn end that would leave the app showing work as still running.

## Details

Review lifecycle-3/l3 at 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

Confirmed at range end in crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:10010-10018. The test for R-ZE9PQ
proves exactly one PendingChanged but compares two Option<usize> positions. If TurnFinished disappears from the live
batch, None sorts before Some, so the ordering assertion passes. The snapshot check examines only pending. Verify by
inspecting the comparison with the left position absent. Require both positions with expect before comparing, ideally
matching the expected turn. No production failure inferred.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
