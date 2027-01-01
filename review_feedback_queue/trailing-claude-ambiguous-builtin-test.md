# The live built-in test never exercises ambiguous commands in the startup catalog

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression that offers Compact on startup when a different command has the same name could pass the test intended to
catch it.

## Details

Review report compact-5/f2 on 222250701cfb01d2749c0bd1c4d8a216b4614408

crates/farhelm-supervisor/src/direct_agent/claude-v2.test.mjs:117-120 defaults commands to [builtin]. Lines 274-294 pass
only changed, check a positive initial catalog and then a negative update. The early removal test bypasses the initial
list at 298-303. Corrected test line references after checking numbered source. Changing only claude-v2.mjs:1013 to
accept any built-in regardless of duplicates or aliases would still pass. Also supply the ambiguous lists as commands
with no early update, verify the initial catalog and refusal, and check SDK calls.

Suggested bucket: other, coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
