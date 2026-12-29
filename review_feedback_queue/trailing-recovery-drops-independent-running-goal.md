# Recovery drops an independent running goal if Codex refuses the first resumed prompt during the scan

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A refused first message can leave a resumed session unusable even when Codex identifies the goal still running and
confirms its settings.

## Details

Review codex-11/l15 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static path under crates/farhelm-supervisor/src/direct_agent/. First start handed off on a resumed thread, no observed
turn yet. A gap hides an independent goal start, so codex/recovery.rs:416-424 saves Pending. During recovery a live
conclusive start refusal takes the submission and retires its local turn at codex/input.rs:611-623,653-666,830-849. The
newest inProgress goal has no receipt for that refused prompt. recovery.rs:476-479 removes it, preventing :486-496 from
reconstructing the active turn. The matching active metadata then fails :501-505,584-604 even with a fresh settings
report. R-2G0T3 at CONTRACT.md:1501-1520 allows a running newest turn independently of a receipt. R-S4ME6 at :2876-2880
preserves independent work on refusal. Compare codex/tests.rs:911-948 with the start lost in a gap before refusal.
Preserve a verified running newest turn independently of submission settlement. Still require the exact client ID to
infer delivery, and fail if unresolved.

Suggested bucket: other, requires a gap coinciding with a first-start race. Confidence: confirmed from source for the
ordering supported by the existing refusal test.

Possible coverage: none.
