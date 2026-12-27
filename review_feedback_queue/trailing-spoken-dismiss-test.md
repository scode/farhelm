# The spoken notice test can miss a missing Dismiss on two of three banners

Reviewed commit: 25e8eba9fd0a6a1fdd150b2435289d46571e229f

## TLDR

The screen reader test would still pass if only one of three notices offered Dismiss.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/f3` at `crates/gui/farhelm-gui/src/settings/transfer_tests.rs:1126`.

Source only. crates/gui/farhelm-gui/src/settings/transfer_tests.rs:1104-1133 promises Dismiss in each case but collects
labels across all three banners and checks Dismiss with any once. One matching label satisfies the assertion regardless
of which notice supplied it. Render each case separately and check both labels in that rendering, or scope the check to
each banner.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none
