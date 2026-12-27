# The table resize test passes if both post-resize link clicks do nothing

Reviewed commit: 34ec0856988587e8970d6cb69a357847edb2abb0

## TLDR

The test can miss a link that stops opening after the pane narrows or widens again.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l6` at `crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs:563`.

crates/gui/farhelm-gui/src/direct_agent/tests/bottom.rs:513-518,537-566 uses one window for three clicks expecting the
identical URL. The link probe confirms geometry, not activation. tests.rs:11891-11898 dispatches without clearing the
last URL. vendor/gpui/src/platform/test/platform.rs:677 overwrites it on open and
vendor/gpui/src/app/test_context.rs:465-466 clones it without consuming. Trace a successful first click followed by no
new writes. Both subsequent assertions still pass. Prime the last URL with a distinct sentinel before each click or
count opens independently.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
