# The disabled-instructions test cannot tell an omitted SDK append from an explicit undefined value

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The resume test passes even when the adapter supplies a field it claims to leave out.

## Details

Review report readiness-1/f1 on 679a30e93171ecddea50e4c28f02442b4d9e0fcc

crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:599-601,622 round-trip the options through JSON before
comparing them. JSON omits undefined object properties. Both claude-v1.mjs:827 and claude-v2.mjs:958 always construct
append: c.append, including when Rust omitted the key. Compare Object.hasOwn(systemPrompt, "append") inside the SDK
fixture, and conditionally spread the property only for provided instructions. R-A6JEC says “Omit the append when
instructions are off.” No evidence the real SDK treats undefined differently or retains prior instructions. Synthesis
distinguishes the two tests. The parameterization at claude-v1.test.mjs:12-19 covers both adapter versions.
claude/setup.rs:488-500 uses command.get("append") and genuinely detects a serialized null or retained append on the
Rust-to-adapter wire. That separate check added in #7441 does not cover the JavaScript SDK boundary. The preset test
still detects an actual stale string and an incorrect snapshot setting.

Suggested bucket: other, test observability and literal contract only. Confidence: confirmed by source.

Possible cover: R-ANJE2, R-A6JEC

Proposed drop: none
