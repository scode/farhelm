# R-GB1W8 summary allows the manual estimate without the audited responder version

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The summary could lead a future implementation to show context estimates for Codex versions whose accounting has not
been verified.

## Details

Review report compact-4/f2 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

Corrected the test line reference against HEAD. All paths relative to crates/farhelm-supervisor/src/direct_agent/.
CONTRACT.md:768-770 says “Except for one recomputed estimate during manual compaction (R-BED4Q), Codex accepts only a
consistent latest-call breakdown for the confirmed root's active turn and known effective model, as a display proxy”.
R-BED4Q requires live support but no version. Detail at :2503-2506 says “Require verified responder version 0.180.0 for
this reading” and “A resumed thread's creator version does not identify its responder.” A verified manual replacement on
0.181.0 with one otherwise matching estimate meets the summary but must leave the meter absent as
codex/tests/compact.rs:241-244 illustrates. Name the version gate and refer explicitly to the manual estimate exclusions
in the summary.

Suggested bucket: other, spec defect only

Confidence: confirmed by text

Possible cover: R-K9N6P permits display only but does not restrict versions

Proposed drop: none
