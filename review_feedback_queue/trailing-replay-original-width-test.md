# The original-width test accepts offsets calculated with the new width

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A resize that saves the wrong cell can pass the test meant to protect the reader’s position.

## Details

Review report scrollback-1/l6 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

At crates/gui/farhelm-grid-model/tests/model.rs:383-419 the second original row starts at cell 4. Using the new screen
width would incorrectly give 3. Both are in the second replacement row covering offsets 3 through 5, so the asserted
index 1 cannot distinguish them. Use a new width of two, where offset 4 belongs to row 2 and offset 2 to row 1, or check
the saved place against an exclusive cutoff of 4.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
