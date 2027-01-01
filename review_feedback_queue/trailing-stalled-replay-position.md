# Returning to a session during a stalled replay ignores a saved line already in the displayed snapshot

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If a replay stalls after delivering the passage you were reading, the stopped viewer opens at the screen instead of that
passage.

## Details

Review report scrollback-1/l5 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

In crates/gui/farhelm-gui/src/terminal/attached.rs:1400-1408 the first replay cut by Detached after a complete screen
publishes staging via terminal.rs:556-560 without the saved-place lookup at attached.rs:1351-1357. The visible snapshot
includes early history, so a place near its start is already available. R-QT6HH requires keeping the snapshot and
waiting for manual reconnect. It does not waive R-SA04J. Compare terminal/set/tests.rs:1730-1755 with a saved top row
among the first three received before detachment. Apply the same eligibility and restore logic to this reveal,
preserving still-owed places and subsequent user navigation.

Suggested bucket: other, only affects a first replay cut after the saved row and before the normal or idle reveal.

Confidence: confirmed by source inspection only

Possible cover: none

Proposed drop: none
