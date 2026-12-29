# Quick switcher test checks computed positions without checking whether the row draws those marks

Reviewed commit: a7f5507a1482837e05d6e4a6288ca461f4a80e26

## TLDR

Removing the highlighting from the sandbox host label would leave the test that claims to check the drawn marks passing.

## Details

Review environment-2/f1 at a7f5507a1482837e05d6e4a6288ca461f4a80e26

Under crates/gui/farhelm-gui/src/session_list/, quick_switcher/tests.rs:2898–2903 promises marks on the drawn label. It
separately checks text and matching, then at :2970–2986 calls mark_positions directly with the label twice. This can
detect a matcher change but cannot catch quick_switcher.rs:1827–1837,1852–1857 rendering the name without marking it or
passing the wrong query. Verify by tracing the assertions, which never read styled ranges. Exercise the production row's
highlighted spans or share a tested representation of the rendered runs.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: R-5Z8ZW cites this test.
