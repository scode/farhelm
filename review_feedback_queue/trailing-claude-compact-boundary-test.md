# The single-boundary test can pass on duplicate filtering alone

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test would miss a regression that reports success after two separate manual history changes.

## Details

Review report compact-5/f3 on 222250701cfb01d2749c0bd1c4d8a216b4614408

crates/farhelm-supervisor/src/direct_agent/claude/compact.rs:1073-1097 sends the same frame twice in the post-dispatch
case. The UUID at 830-832 is identical, so the second event fails freshness at 607-610 independently of the
prior-boundary check at 611. Removing that check would leave this test green. Keep the duplicate case and give a second
manual event a distinct valid UUID in a separate case. Check uncertainty and no summary after a matching result.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
