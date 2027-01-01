# R-BED4Q summary omits mandatory protocol termination when Compact times out

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reader implementing the summary could let the user send again while Codex may still be compacting.

## Details

Review report compact-4/f1 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. CONTRACT.md:763-765 says “An empty reply acknowledges
the request. Only the matching compaction item and successful turn can establish completion. Withhold estimates on
ambiguous evidence (R-GB1W8).” At :2445-2448 the detail adds “If Codex fails to settle by the deadline, report
uncertainty and end the protocol rather than permit a competing prompt on an unknown turn.” Reporting uncertainty after
a bounded wait and reopening input would meet the summary and the general bounded-wait instruction but violate this
requirement. Include the one-minute acknowledgment and thirty-minute operation limits, termination on expiry, and the
pre-dispatch Stop exception at :2451-2454 in the summary. The implementation already fails on timeout at
codex.rs:1131-1139,1192-1200.

Suggested bucket: other, spec defect only

Confidence: confirmed from text

Possible cover: R-KYVNC requires a bounded wait but does not prescribe termination

Proposed drop: none
