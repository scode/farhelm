# A slipped click can still overwrite the clipboard

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You copy an error message and click a tool call to inspect it before pasting. If the pointer slips more than four pixels
and selects a few characters, the row stays closed. When you paste, you get those characters instead of the error. On a
work heading you can get the whole summary.

## Details

Selecting part of a paragraph fixes the original whole-paragraph copy. The remaining risk is accidental selection. The
agreed gesture still copies on release without a separate confirmation (R-85GG7). To reproduce, press a command title,
move just far enough to cross both the threshold and a character boundary, then release.

Suggested bucket: `other`. A brief indication that text was copied could help someone spot the mistake before pasting.
Changing the threshold would need a new decision.
