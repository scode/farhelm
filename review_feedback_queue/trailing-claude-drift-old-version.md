# A readable outdated CLI version after its product label yields FAILED instead of COULD NOT RUN

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The drift suite can report a regression for an installation that only needs an upgrade.

## Details

Review report launch-4/l12 on 8527a2781a05e0e8258fa0dd3812f9b3b3b75ce6

Discovery pass 3 adds direct evidence of accepted label placement.
crates/farhelm-supervisor/src/direct_agent/claude-v1.test.mjs:509-535 explicitly expects readiness with an alphabetic
label before the version and rejects two versions. This case requires no digit in a label.
docs/harness-drift-tests.md:65-68 requires COULD NOT RUN for an outdated CLI. R-A6JEC at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2095-2100 requires one stable version regardless of product
label. With an alphabetic label before a single below-minimum version, claude-v2.mjs:217-223 extracts the version and
claude/probe.rs:166-171 rejects its age. But crates/farhelm/tests/e2e/real_agent_capture/drift/claude_direct.rs:179-207
only reads the first word. With prerequisites otherwise met, :324-329 treats that readiness refusal as a failed trusted
Start. Conversely a leading old version plus another version is classified as too old by drift despite ambiguous output.
Use a CLI-specific single-version check independent of label position and cover both orientations and ambiguity in the
Host tests at :440-510.

Suggested bucket: other, drift verdict only.

Confidence: confirmed for the contract-permitted line shape by source. No claim about current vendor formatting.

Possible cover: launch-2/l11 concerns digits inside a product label in readiness, a separate issue.

Proposed drop: none
