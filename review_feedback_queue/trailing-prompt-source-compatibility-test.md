# The prompt-source compatibility test stopped testing acceptance under format 15

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader that rejects agent-supplied initial prompts from format 15 could pass the test intended to protect the first
supported version.

## Details

Review report launch-5/l15 on a59e25757828a662fd62b7725a6dad0fb6aaf630 changed the helper used by
8a609aff58a320743a42720e738552d83c95797a.

crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:2766–2770 strips the v15 fixture header, adds
synthetic_prompt and wraps it with blob_of. At :2908–2910 that now writes format 17, after moving from 15 to 16 and
then 17. The negative test at :2749–2752 still uses 14. None of the frozen v15 fixtures adopted at :1648–1651 contains
synthetic_prompt. Compare checkpoint.rs:638–644. Raising the source field minimum to 16 would leave these assertions
green. Explicitly use blob_in(FORMAT_V15, &claude) for the positive boundary, optionally retaining the current-format
check.

Suggested bucket: other, regression test coverage only.

Confidence: confirmed by source. The current reader accepts format 15.

Possible cover: R-AE47K, replay group may cover the later helper change.

Proposed drop: none
