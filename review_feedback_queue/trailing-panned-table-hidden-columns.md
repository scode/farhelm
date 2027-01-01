# Dragging beyond a panned table can copy extra hidden columns

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A sideways drag past the visible edge of a wide table can keep adding columns to the clipboard while the visible
highlight stays still.

## Details

Review report selection-2/l9 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

crates/gui/farhelm-gui/src/direct_agent/view.rs:9396-9406 passes the outside point to select_over. At 11649-11714 the
row mounts all cells behind a clip. vendor/gpui/src/elements/div.rs:2203-2210 paints every child. In
crates/gui/farhelm-gui/src/host_text.rs:2021-2025,1485-1491 probes retain full layout bounds. view.rs:9152-9163 chooses
the column with the raw x. Only then does host_text.rs:1515-1535 clamp to the clip, yielding the start of a fully hidden
column and including intervening hidden cells. Compare two endpoints progressively farther outside the same row against
the visible-edge intent at host_text.rs:1513. Clamp horizontal position before choosing the column, retaining the
original point for glyph hits. tests/tables.rs:1174-1218 keeps endpoints visible.

Suggested bucket: other, requires dragging out sideways

Confidence: confirmed by source after tracing clipped canvas callbacks through vendor/gpui/src/window.rs:5194-5202,
style.rs:742 and elements/canvas.rs:66-79. Clipping does not suppress the callback.

Possible cover: R-Z6HX9 includes offscreen cells between endpoints, but does not define an offscreen endpoint.

Proposed drop: none
