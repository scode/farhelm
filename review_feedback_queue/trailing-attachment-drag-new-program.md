# A drag held over an attachment message can send a mouse press to a newly attached program

Reviewed commit: 0453899382f7cfe1bcecb03e20dda8b3d715eb0b

## TLDR

Holding the mouse on a message across reconnection can start a drag in a different screen or program.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l7` at `crates/gui/farhelm-gui/src/terminal/attached.rs:4354`.

Source only. In crates/gui/farhelm-gui/src/terminal/attached.rs:4315-17 only the down event is saved. On reattach
:1274-83 resets reporting and :1223-26 resets selection but neither clears strip_press. Compare the cancellation paths
:808,1844,4700. Moving after replay calls grid_press at :4354, taking the replacement view's mouse mode at :4367-73 and
routing at :4430, not the one pressed. Even a local selection can become program input. Follow a held press through
automatic reconnect before first movement. Cancel deferred presses on stream change and preserve the original recipient
during any delay. Tests exercise inert and competing presses but omit reconnect.

Suggested bucket: other, rare misdirected input without established loss.

Confidence: confirmed by source.

Possible cover: R-GTBE3, R-QGTVP, R-DVRZ1.

Proposed drop: none.
