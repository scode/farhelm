# Finishing background work after a Codex turn leaves the old activity age and can leave the session seen

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

If a command continues after the main turn and the user leaves the session, its later completion can change Running to
Idle with no new activity time or unread indication.

## Details

Review codex-8/l4 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Static trace at range end under crates/farhelm-supervisor/src/. direct_agent/codex/children.rs:567-582,695-704,1085-1129
shows the independent completion removing the last worker. direct_agent/runtime.rs:3987-3996 counts this work for
Running. But direct_agent/codex.rs:1474-1479 exposes only the root turn and waiting count to
runtime.rs:1355-1363,3479-3502. With no root turn or wait on either side of a live completion, that line cannot advance
last_activity_ms. service/ticker.rs:1480-1509 republishes only the old held time. CONTRACT/session-status-row.md
R-NDD3T, R-4WQD3:883-891 and R-ZYMSN tie work and unseen to activity. Include confirmed background transitions in the
activity observation and cover a live completion with no new root turn after the session was marked seen. Keep
reconnect, idle metadata and unanswered questions separate. Synthesis: service/ticker.rs:2050-2095 publishes only a
strictly newer held sample, and does nothing on Idle without one. CONTRACT/session-status-row.md:700-712 R-ZYMSN
excludes samples predating the seen mark. This case requires neither clock skew nor an unreachable host.

Suggested bucket: other, stale age and missing unread cue. Confidence: confirmed by source only.

Possible coverage: service/status/CONTRACT.md:448-464 R-R1Z4Y lists open turns and waits and does not address live
background completion. Its accepted replay gaps do not explain this live case. Distinct from lifecycle-7 l3 reconnect
age.

### Related report from codex-9/l4

Someone who reads the conversation after the main turn ends can miss that a worker subsequently finished or failed.

Review codex-9/l4 at 4202cc9c28b46500c00eb1f7758f80980186f53e

crates/farhelm-supervisor/src/direct_agent/codex.rs:1474-1478 supplies only the root turn and waits.
runtime.rs:3479-3501,1427-1428 never dates a live child completion or failure with no root turn, startup or new wait.
Yet codex/children.rs:424-437 and runtime.rs:3987-3994 change Running to Idle. service/ticker.rs:1480-1481 publishes
only that old time. R-R1Z4Y and R-4WQD3 count observed work and turn ends. Track meaningful live background finishes in
activity accounting, preserving undated replay and unanswered question rules. Check a live linked worker finishing after
the root is read.

Suggested bucket: other, age and unseen indication. Confidence: confirmed for the unchanged timestamp from source. The
product wording does not distinguish child turn ends.

Possible coverage: none
