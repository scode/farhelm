# Long-scroll comparison passes if the sideways turns never pan the table

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A test for scrolling over wide tables can miss a regression where the app swallows horizontal input.

## Details

Review report selection-1/f2 on 7181362cbe08ea84a2d131ab3e28e50d117463e4

Existing gap in a test whose setup changed in #7418. crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:3048-3074
requests initial pan positions without checking them. Lines 3075-3104 check vertical offsets on each event but only
bound final horizontal displacement to at most 9 px. Zero passes in every case, including a swallowed initial pan and
both inserted sideways turns. Check the initial positions and observe the first table column immediately after each
sideways turn, accounting for clamping at each end. This preserves the useful per-event vertical oracle.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: Other pan tests check isolated gestures, not the mixed sequence here.

Proposed drop: none
