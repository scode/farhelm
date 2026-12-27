# The sparse-row check measures the preceding column, leaving the omitted column unchecked

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

The test could miss a change in the width of the column missing from short rows.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f4` at `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:1381`.

In crates/gui/farhelm-gui/src/direct_agent/, table.rs:199-214 parses both sparse inputs as one empty first cell. Only B
is absent. tests/tables.rs:1378-1381 compares B's left edge, which tests A's width. With spare room a change solely to B
leaves that edge fixed. Compare h.columns(&["A","B"]) around each update, separately from the surplus row.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
