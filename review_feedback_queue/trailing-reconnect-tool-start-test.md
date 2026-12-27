# Reconnect timing check misses a tool clock restored from the wrong start

Reviewed commit: 97f67fec0b0d81622eb380211ff6b3b0b007f144

## TLDR

Reconnect timing check misses a tool clock restored from the wrong start.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l6` at `crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:657`.

crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:657 through 680 checks only a turn prefix and the presence
of both labels after reattachment. The exact 50s and 40s comparison at line 650 precedes disconnection. tests.rs:296-302
presents the supplied snapshot, with no deliberate interval offline. A tool restored using the turn start would show 50s
instead of 40s and pass. The trimmed check would even accept a stale tool suffix ending in s). Advance the executor
while offline and require the full line and both labels after reconnect, then only the turn after the cut.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
