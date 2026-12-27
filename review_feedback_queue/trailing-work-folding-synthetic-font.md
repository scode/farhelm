# Work folding tests rely on synthetic text widths for pointer hits and pinned table positions

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

The checks that folding work leaves a link inactive under a stationary pointer and keeps a panned table in place miss
layout errors specific to the actual font.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l10` at `crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:970`.

Confirmed the test setup. Under crates/gui/farhelm-gui/src/direct_agent/, tests/work.rs:970–1005 uses #[gpui::test] and
requires a painted URL at 80 px after collapse. Lines 1351–1392 require a wide table, horizontal motion and unchanged
cell and pinned heading bounds. tests.rs:209–224 measures the supplied fake text system. R-VE9DD in
crates/gui/farhelm-gui/INTERNALS.md:252–256 requires real text for layout-dependent checks. Compare
tests/work.rs:854–855 and run these cases in the same real-text harness, retaining the geometry premises.

Suggested bucket: other, test coverage.

Confidence: confirmed by source. No runtime font failure asserted.

Possible cover: tables-2/l8 concerns separate tests in tests/tables.rs.

Proposed drop: none
