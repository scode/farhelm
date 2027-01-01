# Latest can block the horizontal scrollbar thumb in a short chat

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader panning to the right in a short chat can find that grabbing the thumb to drag back jumps to the latest message
instead.

## Details

Review report selection-1/l3 on b5b510d8e22910960551d2b8b2fd1e3c1e938ee3

Refined geometry after checking exact hit height. In crates/gui/farhelm-gui/src/direct_agent/grid.rs:58,714-737 a long
table's 20 px rail pins to the bottom. At 32 px as in tests/tables.rs:541-566 the bottom 1 px of the track can still be
hit. Consider instead a 22 px transcript (view.rs:15533-15543 permits down to 17). Its 14 px track spans y=5..19.
view.rs:11763-11769,11871-11882 centers it between two 2-cell arrow slots. grid.rs:808-827 centers the jump button
vertically here and shifts it left exactly one slot, placing its right edge at the track end. The button has a 17 px
line plus 4 px padding (components/button.rs:290-297,1317-1318). view.rs:15062-15095,15553-15554 blocks mouse hits
behind it. A sufficiently wide table's rightmost thumb is just 20 px wide
(components/scrollbar.rs:46,49,89-103,247-252), fully under Latest. Check the rightmost thumb bounds as well as the
arrow and jump centers. Reserve space outside the rail for the jump action in compact views.

Suggested bucket: other, limited to short panes and alternate panning controls remain. Confidence: confirmed by source
geometry.

Possible cover: none

Proposed drop: none
