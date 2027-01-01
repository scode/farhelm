# Ambiguous HOME and PATH tests cannot tell whether the SDK loaded before refusal

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The checks could pass if Claude’s SDK was imported before rejecting an ambiguous folder or tool path.

## Details

Review report launch-2/l10 on 181c18e1fa24a35425e53e3208daa1de0a754f12

Confirmed by tracing crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:24–28,303–317,456–468. The global
stub merely defines exports at import. A successful import followed by the same path check gives the asserted frame,
exit and empty stderr for both adapters. The tests detect a missing refusal but cannot prove their named ordering. Use
the distinct import exit already used at :353–356 in both ambiguous-path fixtures. This is a test gap only, not an
observed launch defect.

Suggested bucket: other, test coverage only.

Confidence: confirmed from source.

Possible cover: none

Proposed drop: none
