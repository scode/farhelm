# A resumed Codex session that fails after becoming ready moves old warnings into the next run

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

After a later connection failure in a working resumed chat, old warnings can appear as warnings from the next restart.

## Details

Review lifecycle-8/l2 at 0fcde06d911de46b735b07c786aebe2ddb8c9473 Attribution correction after synthesis: route to
post-ready recovery failure belongs to #7000 (codex-10 through codex-12). #6958 provides the shared predicate. Retain
only as an interface cross-reference here, count once under Codex.

CONTRACT/sessions-restart.md:349-355 limits carrying warnings separately to attempts that never became ready or have
undelivered prompts. crates/farhelm-supervisor/src/direct_agent/codex.rs:1459-1474 reports Ready for an opened root and
Failed for a subsequent failure even with that same root. Output loss during recovery at :1249-1261 calls fail, which
retains the confirmed root and offers Restart (:600-648). With no undelivered prompts, direct_agent/runtime.rs:3388-3407
still classifies this as unfinished. :3364-3373 and direct_agent/transcript.rs:1572-1595 remove all warnings since the
last separator from their context. service/core/direct_agents.rs:1161-1174 separates history before those warnings.
Check a resumed ready root with a warning, later failed recovery and another Restart. Exclude a driver reporting
lost_session or track whether setup completed, preserving the independent prompt exception.

Suggested bucket: other, confusing diagnostic chronology. Confidence: confirmed by source. codex.rs:1369,1387,1500-1511
confirms resume plans retain the ID and a confirmed root remains visible. R-TK73X at CONTRACT/sessions-restart.md:357
explicitly keeps prior Codex history above the separator.

Possible coverage: none
