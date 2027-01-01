# The live erasure test passes on cutoff alone and injects a shift the reset cannot send

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can miss a live reset that restores a different passage after history was cleared.

## Details

Review report scrollback-1/l7 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

At crates/gui/farhelm-gui/src/terminal/attached/tests.rs:1131-1161 the old place is line 20 and the exclusive cutoff is
line 1. Even with no change to clears the cutoff rejects the place at
crates/gui/farhelm-grid-model/src/viewport.rs:239-250. The fixture also supplies shift 1 in the reset frame.
crates/farhelm-supervisor/src/service/grid_stream.rs:856-877 sets scrolled to zero on reset and clears the previous end.
grid_output.rs:490-532 permits nonzero shift only with positive scrolled. Keep the old coordinate inside the replacement
range, vary only clears and check the live view with a zero-shift reset before any subsequent eligible shifts.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source inspection only.

Possible cover: The model test at crates/gui/farhelm-grid-model/tests/model.rs:559 and reconnect test at
crates/gui/farhelm-gui/src/terminal/attached/tests.rs:1375 isolate clear identity outside the live delivery path.

Proposed drop: none
