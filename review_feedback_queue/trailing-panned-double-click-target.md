# A panned text unit can still inherit a double-click after moving under the pointer

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Two clicks separated by horizontal motion of a table can copy a word even when a different part of a long visible escape
is under the pointer.

## Details

Review report selection-2/l12 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

R-85GG7 (CONTRACT/direct-agents.md:1109-1112) requires the same text in the same place. Under
crates/gui/farhelm-gui/src/direct_agent/, view.rs:3069-3079,9220-9250 compares sentence token, column, glyph byte range
and pointer distance, with no painted position. A pan can shift a wide unit by more than 4 px while the stationary
pointer still hits the same range (../host_text.rs:1502-1535). view.rs:11897-11909,11949-11960 and links.rs:1381-1393
suppress the current press only. links.rs:1694-1698 clears suppression at the next primary press.
vendor/gpui_platform_linux/src/linux/wayland/client.rs:559-578,2660-2671,2794-2807 counts matching presses by button,
time and position across scroll. Compare the unit bounds across presses. Retain the existing tolerance for pointer
jitter on stationary ink. Further verification: host_text.rs:1452-1466 merges adjacent glyphs of an escape into one
visual piece. direct_agent/pan.rs:29,182-195 allows a six-pixel pan, enough to move the text while still hitting that
piece. This does not depend on crossing a wrap.

Suggested bucket: other, requires a small pan within a click series

Confidence: confirmed by source for an overlapping unit and a platform double-click

Possible cover: R-85GG7 allows motion of the pointer on unchanged text. This case moves the painted text itself.

Proposed drop: none
