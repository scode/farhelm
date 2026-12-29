# Interleaved Codex reply appends reset horizontal scroll on unchanged tables

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

A wide table jumps back to the first column while someone is reading later columns if the answer continues after another
item arrives.

## Details

Review codex-7/l1 at 76da71620d6d10ad17972f6d9147e07764059ebd

The interleaving premise is confirmed by crates/farhelm-supervisor/src/direct_agent/codex/projection.rs:662-680 and its
projection/tests.rs:22-46, which explicitly expects an append to the earlier ID after another answer. Under
crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:1151-1156 renumbers the reply on each such append even when only
prose after a complete table grows. Every table ID includes that number at 3607. pan.rs:31-35,73-89 therefore gives the
table offset zero and drops its old offset. This also loses the active pan identity (110) used for R-PW8TS. Compare the
table identity before and after an interleaved append. Keep unchanged table IDs and invalidate affected sizing
separately.

Suggested bucket: other, scroll disruption Confidence: confirmed by source

Possible coverage: none
