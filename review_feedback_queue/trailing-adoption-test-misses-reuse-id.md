# The adoption test misses reuse of the same ID range for both saved histories

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

The adoption test misses reuse of the same ID range for both saved histories

## Details

Review codex-6/l8 at 76da71620d6d10ad17972f6d9147e07764059ebd

In crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:4075–4116 turn_core sends a prompt, retaining the
prompt and turn start. Lines 2772–2789 append legacy events after these rows but start the set-aside history at zero.
The two assert_ne! comparisons already compare different positions, so both pass if checkpoint.rs:768 uses the same zero
base as line 753. The test drops the second history at 2790 before its remaining checks. R-AE47K in CONTRACT.md:933–937
requires disjoint ranges. Use identical saved positions in both histories and compare the actual IDs or pin each
expected range directly.

Suggested bucket: other, a gap in the regression test Confidence: confirmed by source

Possible coverage: none
