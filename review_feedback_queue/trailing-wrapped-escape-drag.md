# A drag can deselect an escape as it advances across a wrap

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Dragging forward over a wrapped escape can add the whole escape, lose it at the start of the next line, then add it
again. Releasing there can leave it out of the copy.

## Details

Review report selection-2/l14 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

CONTRACT/direct-agents.md:1093-1097 (R-85GG7) requires the nearest character boundary, a whole escape and no extra
boundary from wrapping. Under crates/gui/farhelm-gui/src/, host_text.rs:1315-1340 groups the escape, but
1358-1363,1437-1473 build distinct visual pieces with the same byte range on different lines. At 1510-1534 each piece
has its own midpoint. Compare the right half before the wrap with the left half after it. The returned byte goes
backwards. direct_agent/view.rs:9182-9186,9287-9288 uses it directly for a single drag. Accumulate advance across all
pieces of the unit and apply one midpoint to their combined length. Check an escape in a column narrower than its
spelling (host_text.rs:3120). Additional reachability check: direct_agent/columns.rs:41-47,248-270,307-313,490 allows
six-cell columns after short initial values. A later eight-character escape exceeds that width.
vendor/gpui/src/text_system/line_layout.rs:450-467 falls back to a glyph boundary in an overlong token. The cases at
host_text.rs:3120-3122 themselves fit in fourteen cells and do not exercise the split.

Suggested bucket: other, limited to wrapped visible escapes

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
