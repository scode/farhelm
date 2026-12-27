# Caret tests redraw before checking, masking a one-frame lag after typing or moving

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

A regression that briefly shows the block at the previous typing position could pass the same-frame tests.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l7` at `crates/gui/farhelm-gui/src/components/tests/text_input.rs:1484`.

crates/gui/farhelm-gui/src/components/tests/text_input.rs:1549-1557 promises same-frame alignment. The arrow checks at
1592-1595 and 1660-1664 settle the key via test_support.rs:316-324. GPUI test mode already draws dirty windows while
flushing effects (vendor/gpui/src/app.rs:2495-2508). one_caret at 1529 calls carets at 1483-1493 which unconditionally
requests another frame via test_support.rs:337-340. vendor/gpui/src/window.rs:3625-3627 returns only that last scene. A
block one layout behind catches up on this unchanged redraw. Inspect the input-caused frame directly, instrumenting the
first paint if necessary, and explicitly refresh only for changes like the unobserved width cell at 1610. The existing
geometry checks still catch persistent offsets.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
