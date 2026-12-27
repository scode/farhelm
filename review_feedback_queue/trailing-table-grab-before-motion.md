# Table columns can change under a grabbed scrollbar before the first move

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

While the user holds a table’s scrollbar thumb still, incoming rows can resize it and change what the next movement
does.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f1` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:8060`.

Under crates/gui/farhelm-gui/src/, components/scrollbar.rs:245-259 sets grab immediately but emits Scroll on press only
for the track. For a thumb press the first notification waits for movement at :418-420. direct_agent/view.rs:8053-8061
sets dragged only then. direct_agent/grid.rs:426 thus lets an update through while the bar already considers itself
grabbed. A first sample row changing the minimum widths of an overflowing table can change its extent and thumb length.
Notify the owner on grab and check new output between mouse down and movement in a_drag_holds_the_columns_until_it_ends,
which currently moves first. This timing gap also existed for early rows before the adaptive change.

Suggested bucket: other, transient positioning error.

Confidence: confirmed by source.

Possible cover: R-PW8TS holds moves while dragging, components/scrollbar.rs:176-180 treats the grab as the drag.

Proposed drop: none
