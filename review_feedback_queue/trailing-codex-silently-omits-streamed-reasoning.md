# Codex silently omits streamed reasoning summaries beyond 64 if the item never completes

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

Codex silently omits streamed reasoning summaries beyond 64 if the item never completes

## Details

Review codex-6/l5 at 76da71620d6d10ad17972f6d9147e07764059ebd

In crates/farhelm-supervisor/src/direct_agent/codex/projection.rs:273,318-319,682-685,615-618 a live part added
notification is skipped and a matching summary delta at index 64 or above returns without a notice. Only a full array
over 64 emits it at 641-657. If stopped before completion, end at 225-245 does not report that omission. R-ZE9PQ in the
module CONTRACT.md:2574-2576 requires a notice. Track the first excess nonempty part per item and notify once, including
on the delta route. The test at codex/projection/tests.rs:236-239 covers only low indices.

Suggested bucket: other, rare omission of a diagnostic Confidence: confirmed for the source path, frequency of long
summaries unknown

Possible coverage: none
