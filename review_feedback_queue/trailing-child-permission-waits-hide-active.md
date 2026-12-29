# Child-only permission waits can hide an active main turn from Restart, desktop Stop and Stop and suspend

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

When the only child waits for approval, the main agent can still take a new task and work on it. Restart can kill that
work without asking. A sandbox can also suspend mid-task.

## Details

Review codex-8/l5 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Source only. Under crates/farhelm-supervisor/src/direct_agent/, CONTRACT.md:2881-2882 and codex/tests.rs:1256-1289
establish that the child wait coexists with an accepted steer on a live main turn and zero background count.
codex/children.rs:695-703 counts only children and outliving commands. runtime.rs:3194,3987-3994 therefore reports
Waiting without background work even for an independently working root. crates/farhelm-proto/src/lib.rs:1053 and
supervisor service/core.rs:4288-4290, service/core/direct_agents.rs:1263-1271,4176-4182 use that same incomplete reading
to decide consent. Check Restart while a fresh main turn works during the child-only wait, with no running siblings.
Keep Waiting visible but convey the independent working root to both checks and suspension, distinguishing root-blocking
decisions. Correction and verification: line 1656 is publication. The actual final close guard is at 1263-1271 and uses
the same predicate as the initial check. crates/gui/farhelm-gui/src/session_list/restart.rs:443-452 omits the question
and consent, and CONTRACT/destructive-consent.md:163-174 exempts only an agent “only waiting for input” in this case.
runtime.rs:3190-3195 uses all pending permissions irrespective of origin. The failure requires no stale reading.
Discovery 3 extension corroborating lifecycle-10/l7 (33914d7caa82490da6501561c52735dcfc346f14):
crates/gui/farhelm-gui/src/session_list/stop.rs:145 and environment.rs:325 use the same incomplete reading for Stop and
Stop and suspend. crates/farhelm-supervisor/src/service/handlers.rs:924-936 checks the current status but reduces it to
the same pair for stop_needs_consent. This extends the affected actions under CONTRACT/destructive-consent.md:163-174
even with no intervening change of state. Merge that record here. Additional route verified under R-CRBR1
(CONTRACT/agent-cli-core.md:449-451): crates/farhelm-helm/src/agent_requests.rs:3376-3425 carries the agent caller's
stop_if_running through the approval and goal checks unchanged to do_restart_session. Thus the same supervisor check can
also accept an approved agent Restart without --stop-if-running during this state. This concerns the work flag, not an
absence of the separate launch approval. Discovery 4: Merge lifecycle-7/l11 for Restart with.
CONTRACT/sessions-lifecycle.md:487-490 R-6S5D7 explicitly withholds consent for plain Restart in the editor. Under
crates/gui/farhelm-gui/src/launcher/, view.rs:2962-2987 uses reports_work for the button and :2016-2033 for the warning
and consent. Lines 2341-2346 and request.rs:962-978 pass the resulting false through to the same supervisor checks.
Include edited settings with a resumable thread in verification.

Suggested bucket: highest, because Restart can terminate an active process and discard in-progress work without the
expected confirmation. Confidence: confirmed by source for the missing guard. Actual lost work depends on the task.

Possible coverage: CONTRACT/sessions-restart.md:272-285 R-ZHVGQ lists running children and outliving commands, as does
crates/farhelm-proto/CONTRACT.md:732-741 R-SCEC9. Neither explains omitting a known working main turn. The accepted weak
activity detection gap does not account for this direct agent whose open turn and child-only wait are both known.
R-2AHS7 requires checking work even without a status change.

### Related report from lifecycle-7/l11

The settings editor can offer plain Restart without its work warning even though the main Codex task is running.

Review lifecycle-7/l11 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Additional surface for codex-8/l5 only. In crates/gui/farhelm-gui/src/launcher, restart_with_tests.rs:2667-2673
establishes the direct Codex route. With a resumable thread and no active goal requiring consent,
view.rs:2962-2987,2016-2033 uses reports_work for the action name, warning and captured consent. :2341-2346 and
request.rs:962-978 send false. crates/farhelm-supervisor/src/service/core/direct_agents.rs:4176-4182,1263-1271 accept
that answer under the same incomplete observation established by direct_agent/codex/tests.rs:1256-1289.
CONTRACT/sessions-lifecycle.md:487-490 explicitly says plain Restart gives no permission to stop a working agent.
Include edited restart alongside the plain action when checking the shared fix. The positive background flag fixture in
restart_with_tests.rs:1481-1486 misses this case.

Suggested bucket: highest, same risk of interrupting active work without consent as the parent finding. Confidence:
confirmed by source for the warning omission. Actual loss depends on the task.

Possible coverage: Merge into codex-8/l5, separate from lifecycle-10/l7's Stop surface.

### Related report from lifecycle-10/l7

Stop can end an already working Codex main turn without asking while its only worker waits for a decision.

Review lifecycle-10/l7 at 33914d7caa82490da6501561c52735dcfc346f14

Additional affected operation for codex-8/l5, not a separate root cause. At
crates/gui/farhelm-gui/src/session_list/stop.rs:107-114,144-162,393-404 a tabless Waiting row without background work
and with Skip off dispatches immediately with refuse_if_working set. environment.rs:324-325,549-570 misses this same
work on a complete otherwise quiet listing. Under crates/farhelm-supervisor/src/, direct_agent/codex/tests.rs:1256-1289
shows a child-only permission pending with zero background count while the main turn accepts a steer.
direct_agent/runtime.rs:3189-3200,3987-3994,5013-5027 reads the current open turn but maps it to Waiting.
service/handlers.rs:924-936 and service/core.rs:4284-4290 pass only Waiting and false to
crates/farhelm-proto/src/lib.rs:1053-1056, so the work guard passes. No change of state between checking and stopping is
necessary. Compare that driver's simultaneous state to the guard inputs. Carry independent foreground activity through
listing and admission while preserving Waiting and excluding genuinely blocked roots.

Suggested bucket: highest, can terminate in-progress work. Confidence: confirmed by source for omitted consent, actual
loss depends on the work. No execution.

Possible coverage: Merge this Stop-specific consequence with codex-8/l5. R-94YRK imports R-ZHVGQ, which accepts weak
detection but does not explain ignoring an independently active root known to the core. R-9BG71 requires a desktop Stop
without work consent to refuse working agents.
