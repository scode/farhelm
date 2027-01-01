# Sideways scrolling on a final screen leaves a delayed vertical jump armed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After reopening a stopped full-screen program in a narrower pane, scrolling sideways to inspect its last frame can still
leave the reader pulled back to older output.

## Details

Review report scrollback-1/l4 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

In crates/gui/farhelm-gui/src/terminal/attached.rs:1338-1357 a replay idle reveal with the screen but only early history
installs a pending place. R-7BF1B allows horizontal scrolling here. At 2501-2523 a narrower frozen frame permits
panning. Arrows at 1614 and sideways or Shift-wheel at 1802-1815 consume the action via pan_by at 1709-1730, changing
pan without calling cancel_restore. Compare crates/gui/farhelm-gui/src/terminal.rs:619-624,638,653,707 with sync at
724-741 when the saved row arrives. This contradicts R-SA04J. Check the existing idle replay scenario with a retained
wider final screen and a horizontal move before the final chunk. Cancel the restore on user panning in the shared
handler.

Suggested bucket: other, the jump requires an ended alternate screen and a partial replay.

Confidence: confirmed by source inspection only

Possible cover: none

Proposed drop: none
