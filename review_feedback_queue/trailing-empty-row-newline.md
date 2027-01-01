# Copy loses the final newline when a selected empty table row gains text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Copying the same highlighted span again after more output can silently drop the final empty spreadsheet row.

## Details

Review report selection-2/l6 on 2c2fd40fe6fea1800b9f2efcf4a8e0fffb11e209

Under crates/gui/farhelm-gui/src/direct_agent/, table.rs:193-214 gives a lone opening pipe one explicit empty cell.
transcript.rs:3997-4019 retains it. A drag from above to below the last row ends at byte zero there (view.rs:9360-9398).
Copy includes that empty row at 9495-9513. When text arrives in that cell, the occurrence, row, cell and zero boundary
all survive (2990-3036,9637-9652). The same range now skips that row because shown is nonempty. Compare the two joins.
R-85GG7 and R-Z6HX9 require a stable span and explicit empties. Preserve endpoint participation with the selection
instead of inferring it from current length.

Suggested bucket: other, limited to an empty endpoint during streaming

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
