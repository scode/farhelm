# A delta with its start lost in the gap prevents recovery of the missing reply from history

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A reply already available from Codex can stay blank during recovery and while the agent keeps streaming. It can remain
absent if no final snapshot arrives.

## Details

Review codex-11/l9 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static review at 6551db148. Under crates/farhelm-supervisor/src/direct_agent/, codex.rs:826-828 marks every item
notification before projection. If item/started fell inside the gap, a subsequent item/agentMessage/delta during the
scan records a live key at codex/recovery.rs:173-185. codex/projection.rs:301-321 discards the delta because there is no
open item. Turn::project at codex/recovery.rs:365-390 then suppresses even the full history snapshot for that key. Later
deltas still lack a row. Even deliberately ignored reasoning updates at projection.rs:270-275 can suppress a summary.
R-2G0T3 calls for merging history while preserving actual live updates. Track whether a live update established or
changed a projected item before suppressing its snapshot. Compare a missing start followed by a delta and a history
snapshot against the known-start case in live_snapshots_win_except_for_a_withdrawal.

Suggested bucket: other, requires a gap and a later completion can restore the text. Confidence: confirmed source path.

Possible coverage: codex-6 l6 concerns appending to an existing row, distinct from failing to establish a missing row.
