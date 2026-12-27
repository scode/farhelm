# Table indentation and pan tests use fake font metrics for cell geometry

Reviewed commit: f129acaab7ef978c6849c7d2d7fed7cfe6c01891

## TLDR

The checks for indentation, the last column fitting after panning and a link moving under the pointer miss layout errors
specific to the shipped fonts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-2/l8` at `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:174`.

Commit `f129acaab7ef978c6849c7d2d7fed7cfe6c01891` and 934c10635c3f279c4203a4d7ef577312feb4d3eb

Under crates/gui/farhelm-gui/src/, direct_agent/tests/tables.rs:174–218 and 504–529 use #[gpui::test].
direct_agent/tests.rs:209–224 measures the supplied fake system. The former compares bounds divided by cell width and a
computed right edge, and the latter depends on a wrapped address landing at an exact coordinate. Both can catch logical
mistakes with fake widths but R-VE9DD (../INTERNALS.md:252–256) requires real text for layout-dependent tests. Use
launcher/view_tests.rs:4316–4332 as tests/reach.rs does and verify the unchanged column widths in the movement test so a
column change alone cannot mask a missing pan check.

Suggested bucket: other, test coverage.

Confidence: confirmed by source. No font-specific failure observed.

Possible cover: none

Proposed drop: none
