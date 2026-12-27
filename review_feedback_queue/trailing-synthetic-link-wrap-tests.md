# Two approval and hover tests rely on wrapped link geometry with GPUI’s synthetic font

Reviewed commit: 34ec0856988587e8970d6cb69a357847edb2abb0

## TLDR

The tests verify the hover behavior over a long address laid out with fake character widths. They do not establish the
same overlap with the desktop font.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/f2` at `crates/gui/farhelm-gui/src/direct_agent/tests.rs:16895`.

Commit `34ec0856988587e8970d6cb69a357847edb2abb0` (changed wrapped-link fixture, pre-existing synthetic font use)

crates/gui/farhelm-gui/src/direct_agent/tests.rs:16895 routes the long address through the new top-of-pane helper. Both
#[gpui::test] callers at 16923-16958 and 16998-17014 explicitly need the address to wrap to another line and overlap the
disclosure or card. Their premise checks do establish the geometry with the stub.
crates/gui/farhelm-gui/INTERNALS.md:252-256 (R-VE9DD) requires real text for wrapping-dependent tests. Use
with_real_text_system as at tests.rs:12029-12030 and keep the overlap assertions. Additional verification of the fixture
premise: tests.rs:203-222 and test_support.rs:248-260,644-649 use the supplied context.
vendor/gpui/src/app/test_context.rs:151 and vendor/gpui/src/platform/test/platform.rs:145-151 select NoopTextSystem for
that default context.

Suggested bucket: other, test contract only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
