# Triple-click dragging into the margin of a wrapped row selects a partial line

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Extending a line selection into the margin beside the first wrap of another paragraph selects only part of that
paragraph.

## Details

Review report selection-2/l5 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Corrected references after checking later commits. crates/gui/farhelm-gui/src/host_text.rs:1502-1535 returns a visual
caret but no glyph beyond ink. crates/gui/farhelm-gui/src/direct_agent/view.rs:9182-9194 returns that caret twice before
checking for triple clicks, then 9287-9288 uses it as the moving end. R-85GG7 requires logical line or cell extension.
Check both directions at a wrap. Gate the initial press on ink and expand a triple drag to the whole destination line or
cell before the no-glyph fallback.

Suggested bucket: other, limited to a specific selection gesture

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
