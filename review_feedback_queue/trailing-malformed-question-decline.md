# The agent can receive a decline for a malformed question instead of an invalid-parameters error

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

The agent can receive a decline for a malformed question instead of an invalid-parameters error.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-2/l4` at `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:553`.

Clarified attribution because the protocol decline does not name who declined. In
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:543-555 an unsupported fractional integer minimum exits
before a mistyped maximum or default is read. Likewise 635-651 stops at an unsupported option before a later option
missing its value. read_fields checks later properties but cannot recover skipped checks in the same property.
acp.rs:4352-4365,4412-4415 therefore returns decline in an open turn instead of -32602 (R-FW5K0, CONTRACT.md:1519-1532
in that module). Validate shape first or defer unsupported errors until all known parts are checked. The
malformed-after-unsupported test uses separate properties.

Suggested bucket: other, wrong protocol result for combined invalid inputs

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none

Synthesis: acp/elicitation.rs:323-326 documents first-error precedence within one property. This is intentional in code
but the first matching row of R-FW5K0 and the wrong-type rule do not make that exception. acp/tests/questions.rs:773-786
would catch a cross-property regression, not this one.
