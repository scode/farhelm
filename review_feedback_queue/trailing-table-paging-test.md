# Paging test can exercise Transcript twice without reaching a table

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The paging test can miss a broken keyboard handoff from the transcript into a wide table.

## Details

Review report selection-1/f3 on 7181362cbe08ea84a2d131ab3e28e50d117463e4

crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:1792-1803 changed the Shift+Tab sequence to pass Latest. It only
requires some focused ID and prints it on failure. If the second handoff leaves focus on Transcript it exercises exactly
the same page movements and passes, since view.rs:6812-6832 handles the same keys for both stops. Assert the intended
stop before each measurement, first Transcript and then the table pan stop.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: tests/tables.rs:2611 separately checks reaching a table in a different layout.

Proposed drop: none
