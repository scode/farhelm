# The expanded-link sizing test hides an incorrectly measured destination behind a longer value

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

The test can pass even if expanding a link incorrectly makes its full address count towards column width after a font
change.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:1409`.

Under crates/gui/farhelm-gui/src/direct_agent/, tests/tables.rs:1025,1376-1409 places a 54-character row in A before
expanding the shorter link, then compares only settled cell widths in a roomy pane. Even counting the opened Markdown in
the sample instead of the label, columns.rs:257-274,492-505,582-591 still permits A to fit that longer row and B to fit
its minimum, the same one-line result. Use a destination longer than the other values, with enough room to distinguish
the two, and check immediately on expansion as well as after changing text size.

Suggested bucket: other, coverage gap only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
