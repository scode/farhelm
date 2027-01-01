# A single drag returning to its origin on a work heading still copies the summary

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Dragging away and back on a work heading replaces the clipboard even though the pointer returned to its starting point.

## Details

Review report selection-2/l7 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

In crates/gui/farhelm-gui/src/direct_agent/view.rs:9147-9149 hit_text always returns both ends of a work heading. Even a
single press retains both at 9253-9263. With movement latched, 9287-9288 and 2958-2959 cannot collapse this range and
3041-3043,9429-9435 copy it. R-85GG7 at CONTRACT/direct-agents.md:1101-1103 empties an ordinary drag on return. Make a
return to the original press empty for one click while retaining the drag veto and the full summary when selected. Check
a round trip versus a drag ending elsewhere.

Suggested bucket: other, confined to work headings

Confidence: confirmed by source for round trips

Possible cover: R-Z6HX9 requires an indivisible heading but does not require a nonempty selection on return.

Proposed drop: none
