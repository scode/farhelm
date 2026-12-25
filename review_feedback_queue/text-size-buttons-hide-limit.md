# The text size buttons still look usable at the smallest and largest size

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone enlarging the terminal text for a big screen or weak eyesight keeps pressing the larger-text button. At 28 the
text stops growing, but the button still reacts to the pointer and its hover help still says "Larger terminal text". The
same happens with the smaller-text button at 9. Nothing says that a limit was reached, so the button looks broken.

## Details

`step` (`crates/gui/farhelm-gui/src/terminal/text_size.rs:154`) returns without doing anything when the clamped size
equals the current one. `controls` (same file, from line 201) builds both magnifier buttons with constant hover help and
no disabled state, although it already has the current size in `points`. The readout between the buttons shows the
number, which is a partial hint only.

Verify: read those two functions, or render the header with a stored size of 28 and look at the larger button.

Fix: disable the button at its end of the range, with help such as "Largest text size" or "Smallest text size", as other
unavailable controls in this row explain themselves.

Suggested bucket: `other`, because it is small and the readout gives a hint. Confidence: confirmed from source.

Possible cover: R-1G35Z (`CONTRACT/terminal-core.md`) says the size moves within a fixed range and R-WNZFC
(`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) fixes it at 9 to 28. Neither addresses what the buttons show at the
ends.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
