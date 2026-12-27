# The setup-line test would pass with focus lost outside Settings

Reviewed commit: f3b5e56ca76f917209ce712e063a0ae27a4019c9

## TLDR

The regression test claims keyboard focus stays on the dialog when no key control is needed, but would also pass if
focus disappeared.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `settings-1/l6` at `crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1745`.

In crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1713-1750 the unreadable-key and reminder cases only check
!focus_in(cx, "settings-body"). That ID belongs to the page pane (settings/frame.rs:436). test_support.rs:741-752
returns false for zero focused nodes and for focus outside that pane. A visible heading does not establish focus. Check
the dialog focus handle positively in these branches. The missing-key branch already tests its button directly.

Suggested bucket: other, incomplete test assertion only.

Confidence: confirmed by source, no runtime focus failure asserted.

Possible cover: none

Proposed drop: none
