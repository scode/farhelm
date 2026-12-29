# After lost output, Codex can join unrelated reply fragments into one paragraph or table

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

After lost output, Codex can join unrelated reply fragments into one paragraph or table

## Details

Review codex-6/l6 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Attribution corrected after checking the original on_gap. 76da71620d6d10ad17972f6d9147e07764059ebd added the projection
but failed the run on gaps, so the defect first became reachable in #7000.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1539-1543 emits a gap. codex.rs:1263 then calls
codex/projection.rs:225-245, which keeps open answers and their prefixes. At codex.rs:826-829,875-876 and
codex/projection.rs:318-319,673-680 a live delta for the same item still appends under the old ID.
codex/recovery.rs:173-181,378-381 marks that key live and skips its history even when the live update supplied no
prefix. GUI crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1330-1342,1127-1151,1579-1586 concatenates in the
original slot before the gap notice. This joins text across missing output, including a potential table header and
delimiter across a gap, contrary to CONTRACT/direct-agents.md:1088 (R-PW8TS). A later full completion can fix it. Until
then the user can read and copy an invented continuous answer. Track incomplete open items across a gap and require a
full baseline before continuing them, preserving the ID for corrections and withdrawals. recovery.rs:682-714 tests a
full live snapshot, not a delta. Recovery caller added in 0fcde06d9.

Suggested bucket: other, display corruption during gap recovery Confidence: confirmed by source for a same-item delta
before recovery finishes

Possible coverage: none
