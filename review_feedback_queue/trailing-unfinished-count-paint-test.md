# The narrow work heading test passes if the unfinished count is never painted

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

The test would miss a heading that hides unfinished work even with room for the whole message.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/f1` at `crates/gui/farhelm-gui/src/direct_agent/tests/work.rs:938`.

Under crates/gui/farhelm-gui/src/direct_agent/, CONTRACT.md:559–565 requires cutting the trailing status last.
tests/work.rs:870–891 expects identical painted states with and without the unfinished call. Lines 909–948 check the
full accessible label but discard dot-prefixed trailing text when collecting the painted state. The copy check at 959
uses the full summary independently. Inspect the assertions against the case where the trailing element alone is omitted
after its width was reserved. Check its actual painted value and visible width at full size and through the earlier
shortening stages.

Suggested bucket: other, missing regression coverage.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
