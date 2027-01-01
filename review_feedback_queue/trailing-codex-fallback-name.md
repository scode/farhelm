# A Codex task whose displayed name matches its numbered fallback loses that name on pathless metadata

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A child named like its automatic number can revert to a random nickname, making the pinned task harder to identify.

## Details

Review report chat-2/l2 on b16d5820cf1f01f704c6e14749b92d8b46495cb3

In crates/farhelm-supervisor/src/direct_agent/codex/children.rs:111-114, 413-419, 583-586 activity stores the path after
removing the root prefix. At 482-508 verified metadata supplies a nickname. Lines 140-151 infer the source from equality
with the generated words at 132-134. Thus a path spelling Subagent followed by a space and the row number is mistaken
for an unassigned name. Trace the early-activity then pathless lookup case at 862-870 with equal display strings.
R-ZE9PQ in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:3189-3197 allows only the actual fallback number to be
replaced. Preserve source separately through adoption with compatible handling of old checkpoints.

Suggested bucket: other, display only. Confidence: confirmed by source for the documented input domain. Frequency and
vendor naming restrictions outside this tree are unknown.

Possible cover: R-ZE9PQ's older-build exception does not cover a fresh row.

Proposed drop: none
