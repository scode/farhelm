# The child retry test never sends a valid parentless retry during a root preview

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test could miss a regression that cuts off the main answer when Claude reports a child retry on the root tool.

## Details

Review report children-1/f5 on 402dbf651e2312bcf4bac5f80272e833aa249357

Under crates/farhelm-supervisor/src/direct_agent, R-ZE9PQ in CONTRACT.md:3123-3125,3292 requires a child retry to
preserve the preview. claude/mod.rs:3042-3084 sends the valid parentless retry before starting any reply. During
streaming the parentless case has an empty UUID, which fails the guard at :587. The valid case then has a parent ID,
which already excludes it from root processing at :25-29,483. A regression ending the preview only for valid
root-attributed child retries would pass. Exercise a fresh valid parentless retry after the first visible delta and
check that the next delta appends to the same item, including across restore.

Suggested bucket: other — test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
