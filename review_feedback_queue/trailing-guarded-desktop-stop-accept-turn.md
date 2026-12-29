# A guarded desktop Stop can accept a new turn on the same run after its work check but before durable Stop intent

Reviewed commit: 33914d7caa82490da6501561c52735dcfc346f14

## TLDR

Stopping an idle direct agent without confirming work can end a prompt the session accepts while Stop is pending.

## Details

Review lifecycle-10/l1 at 33914d7caa82490da6501561c52735dcfc346f14

Synthesis narrows the issue to the same run, distinct from lifecycle-1 f1. The desktop sends refuse_if_working for idle
agents with Skip off (crates/gui/farhelm-gui/src/session_list/stop.rs:108-114,393-404). Under
crates/farhelm-supervisor/src/, service/handlers.rs:824,919-936,994-1002,1119-1129 holds the lifecycle claim but
direct_agent/runtime.rs:5013-5016 releases the core lock without reserving the runtime. service/sweep.rs:2578-2591
awaits intent through service/core.rs:19273-19278 before reaping. The connection dispatches Stop on a handler task and
can keep routing input on that same connection (service/connection.rs:347-350,454). The intermediate process check at
service/handlers.rs:1055-1071 verifies the child, not its work. A viewer prompt arriving after the sample but before
that write commits takes only attachment and state locks (service/direct_stream.rs:388-393,426-429 and
direct_agent/runtime.rs:4948-5007). It can start a turn on that same run. R-650Q4 protects handoff against runtime
closure, but R-BYFGV leaves this runtime serving the transcript. Even if a prompt is later recoverable, an already
started turn and its processes can be interrupted. No second check precedes the sweep. Input accepted before the sample
is covered by runtime/tests.rs:4438 and the core reading. Input first received after durable intent is unnecessary to
this finding. Compare close_if at runtime.rs:5031-5036. Reserve input atomically with the successful work check while
keeping the transcript readable, and undo the reservation on failure.

Suggested bucket: highest, accepted work can be ended without approval. Confidence: likely, the source permits the
ordering. No timing observed and the intended cutoff between sample and durable intent is not explicit.

Possible coverage: R-JGQCF and R-5939G specify the sample but do not expressly accept this gap under R-9BG71. R-1K60C
(CONTRACT/agent-cli-core.md:495-500) concerns an agent's Stop card, where a new main program is covered and
crates/farhelm-helm/src/agent_requests.rs:647-661 explicitly sets refuse_if_working false. That permission does not
extend to desktop Stop.

### Related report from lifecycle-7/l4

A prompt accepted while an idle agent is being stopped can start work that Stop ends without asking.

Review lifecycle-7/l4 at 33914d7caa82490da6501561c52735dcfc346f14

This is corroboration of lifecycle-10 l1, not a second defect. The idle desktop row with confirmations enabled sends
refuse_if_working (crates/gui/farhelm-gui/src/session_list/stop.rs:107-114,141-147). A prompt already in transit
suffices if it reaches the core after the check. Under crates/farhelm-supervisor/src, service/handlers.rs:802-824
explicitly leaves input flowing while Stop runs on a separate task. The lifecycle claim excludes a competing Restart but
direct_agent/runtime.rs:5013-5016 returns an unlocked reading to service/handlers.rs:919-936,994-1002.
service/direct_stream.rs:388-393,426-429 and direct_agent/runtime.rs:4948-5007 can deliver an attached prompt before
service/sweep.rs:2578-2591 completes durable intent and reaps. service/handlers.rs:1119-1129 doesn't sample again.
Compare service/core/direct_agents.rs:4392 and direct_agent/runtime.rs:5031-5043, which explicitly document why
lifecycle exclusion alone cannot exclude input. Reserve input atomically at guarded Stop admission, undo on refusal,
preserve transcript. crates/farhelm-helm/src/sessions.rs:3494-3518 clears the settling flag only after success. A
delayed reply neither prevents nor causes the input gap.

Suggested bucket: highest, accepted work can end beyond the consent given. Confidence: likely. Static interleaving, no
timing observed. Cross-check delivery ordering of a pending prompt vs Stop admission in lifecycle-10. The intended
consent cutoff between sampling and intent needs cross-group review.

Possible coverage: lifecycle-10 l1. CONTRACT/destructive-consent.md R-9BG71:153-170 requires refusal “at the moment it
acts”. crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:597-606 R-JGQCF requires a sample before intent without
expressly accepting intervening work.
