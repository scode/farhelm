# The collision test can pass before either SDK callback reports a decision

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test catches a wrong callback answer but can miss an answer that never arrives.

## Details

Review report permissions-1/l8 on 085e492923811ee56591cda5eed4eb86dfe05b89

At e9b79ca5 under crates/farhelm-supervisor/src/direct_agent/, claude-v1.test.mjs:183-187 checks both outcomes only
after Promise.all resolves. The parent at :847-858 checks the collision frame, EOF, exit 1 and stderr. Those all come
from fail and stop even independently of the pending callback settlement loop (claude-v2.mjs:36-58,
claude-v1.mjs:25-46). The mock close is empty, stdin is destroyed, and events runs detached (:995 in v2, :864 in v1).
Unresolved promises alone do not keep Node alive. Require a positive fixture acknowledgement after checking both
denials, for example a distinct stderr marker alongside the expected diagnostic. The production loop currently does
settle them.

Suggested bucket: other, test sensitivity only.

Confidence: confirmed by source and Node lifetime semantics, no execution.

Possible cover: none.

Proposed drop: none.
