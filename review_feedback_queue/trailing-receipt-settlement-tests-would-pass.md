# Both receipt settlement tests would pass if the pump immediately declared every outstanding write lost

Reviewed commit: da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

## TLDR

Tests meant to protect against unnecessary warnings would pass even if Farhelm stopped waiting for confirmation.

## Details

Review terminal-8/l6 at da3e4a1eefde9c39fb4fd1bea6f16fa0f0953e42

Source review resolves the lead. In crates/farhelm-supervisor/src/service/grid_stream/tests.rs:1486-1499 closing
admission is the only synchronization before disconnect. A premature Unknown already in the watch satisfies wait_for. At
:1526-1531 the paused clock has no elapsed-time assertion. Both paths expect the same Unknown as the timeout in
grid_stream.rs:1429. Replacing the receipt wait with an immediate Unknown whenever a receipt exists would satisfy both
tests, violating R-CR6XP. Check that a held write confirmed before the deadline yields no warning, and verify elapsed
virtual time on the timeout path. The status-first test at :1435-1470 checks precedence independently.

Suggested bucket: other, regression coverage only. Confidence: confirmed by source.

Possible coverage: none
