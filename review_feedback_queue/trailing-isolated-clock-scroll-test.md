# The isolated tool-clock test never scrolls away from the newest output

Reviewed commit: 97f67fec0b0d81622eb380211ff6b3b0b007f144

## TLDR

The isolated tool-clock test never scrolls away from the newest output.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-3/l7` at `crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:277`.

crates/gui/farhelm-gui/src/direct_agent/tests/pinned_time.rs:277 through 312 promises to keep a reader’s place but
starts with following enabled (view.rs:2473), attaches and presents without scrolling (tests.rs:296-310), then compares
the unchanged offset and extent (tests.rs:12705-12708). A tick forcing the view back to the bottom would leave this
comparison unchanged. Scroll up and assert the initial offset is away from the bottom before resetting the render count.
The one-second redraw check itself is sound because test_support.rs:365-369 advances without requesting a frame.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
