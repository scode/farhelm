# Denial projection assertions miss call IDs or input copied outside the event object

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test could pass even if Claude’s adapter copied denied tool input or call IDs into the surrounding message.

## Details

Review report permissions-1/l7 on 2c38739e2e4f66347d144c4e4282065a1de05878

At e9b79ca5 in crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:151-166 the fixture supplies both fields.
Lines 339-344 check the version and return a full frame. Lines 686-716 compare only .event for all four responses. The
test catches copying into that object, but would miss a sibling field. Check each full frame against the expected
version, type and event, as for the requests at :862-878. The current adapter wraps the projected object at
claude-v2.mjs:835-836. No present copying claimed.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source.

Possible cover: adapter-1/f3 has the same assertion gap for partial replies in a different test. Can consolidate with
that change.

Proposed drop: none.
