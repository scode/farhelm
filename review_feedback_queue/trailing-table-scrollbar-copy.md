# Dragging onto a table scrollbar can copy text from the following paragraph

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A selection released over the bar below a wide table can unexpectedly include part of the next line, even offscreen.

## Details

Review report selection-1/l7 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Cross-group interaction with #7512. In crates/gui/farhelm-gui/src/direct_agent/geometry.rs:548-553 the unpinned rail
occupies a gap after the last body row. first_below at :511-515 returns the following row anywhere in this gap.
links.rs:1907-1948 follows a drag window-wide. view.rs:9358-9406,9268-9288 resolves that row without checking its top,
and ../host_text.rs:1511-1535 maps the rail's X to a caret on the following row's first line despite the Y being above
it. The clip only guards glyph hits. The release copies through that caret (view.rs:9422-9435). Trace a table followed
immediately by a prose line, ending a drag midway along its rail. Clamp to the table boundary there. Also account for
the pinned rail where geometry points behind it. Discovery comparison: distinct from selection-2/l9. This occurs at an
in-bounds X over a gap, even with a single following prose probe. Clamping X before column choice cannot correct the row
chosen by Y. CONTRACT/direct-agents.md:1093-1103 (R-85GG7) requires the nearest text boundary across a table edge. The
pinned heading case at :1320-1326 does not cover the rail.

Suggested bucket: other, wrong clipboard span on a boundary.

Confidence: confirmed from source for the unpinned rail with following visible prose.

Possible cover: R-85GG7, R-PW8TS, R-NZ6AQ. No explicit rail endpoint exception.

Proposed drop: none
