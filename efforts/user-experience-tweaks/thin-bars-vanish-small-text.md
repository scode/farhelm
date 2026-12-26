# Thin bar characters vanish in some columns at small text sizes on an ordinary monitor

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with an ordinary (1x) external monitor makes the terminal text a little smaller than the default. Programs that
draw thin side bars or fine meter steps with one-eighth block characters now show gaps: the same character is drawn in
one column and missing in the next.

## Details

Confidence: confirmed from the module's own note, not observed. Suggested bucket: `other`, cosmetic and only at small
sizes on a 1x display.

`crates/gui/farhelm-gui/src/terminal/blocks.rs:9-12` says that an eighth-wide part "is narrower than one device pixel on
a 1x display at small sizes (0.9 of a pixel at 12 points)", that each edge is rounded to a device pixel on its own, "so
in some columns it rounds away to nothing", and "Known and left as is". At the default 14 points an eighth is about 1.05
pixels and is drawn. Terminal text goes down to 9 points (R-WNZFC). The characters are U+258F, U+2595, U+2581 and
U+2594.

Fix: when a part is painted, give it at least one device pixel in each direction.

Possible cover: only that code comment. It gives no reason, and no rule accepts the gap. R-PT2FR's list of accepted
differences does not include it.

This came from the whole-product user-experience review, by source reading only.
