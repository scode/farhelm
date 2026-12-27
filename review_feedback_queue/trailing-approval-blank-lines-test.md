# Approval isolation test would pass if blank message lines collapsed

Reviewed commit: d772fa9d8995110fc35c75e33432d5a10b8346b1

## TLDR

The test says it checks the space left by an empty line, but would miss a change that removes that space.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l11` at `crates/gui/farhelm-gui/src/approvals/card_tests.rs:716-717`.

In crates/gui/farhelm-gui/src/approvals/card_tests.rs:716-717,743-789 the first and last rows have their original source
indices and the check only excludes a named middle node. In card.rs:843-854 the empty row gets no ID. Removing its
minimum height would collapse it without changing any tested ID, label or painted string. region_tests.rs:2231-2248
counts only painted rows. Check the vertical distance between these two short rows with real text or narrow the stated
claim. Source only, current code supplies the height.

Suggested bucket: other, test-only gap.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
