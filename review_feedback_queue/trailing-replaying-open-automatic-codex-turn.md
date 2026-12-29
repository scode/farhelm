# Replaying a still-open automatic Codex turn resets activity age to reconnect time

Reviewed commit: ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f

## TLDR

Reconnecting to Codex can make an old ongoing turn look newly active when no new output has arrived.

## Details

Review lifecycle-7/l3 at ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f (later Codex activation, correcting attribution after
checking history. The reviewed e026edce81ed4784e44ffdc3179937b92279b7f0 contract covers the symptom, the generic
comparison is from 88294d2c7d89e7889b108f35f607415c9663df54).

Source trace under crates/farhelm-supervisor/src. Adopt an idle checkpoint with a subsequent root turn/started in the
host journal, no prompt and no completion. direct_agent/runtime.rs:1340-1350 classifies it as replay,
direct_agent/codex.rs:847-848 and direct_agent/codex/input.rs:757-770 begin an autonomous turn even without event time.
That changes open_work from None to Some (codex.rs:1474-1478, codex/input.rs:224-230).
runtime.rs:1382-1404,1423-1428,3499-3501 uses the current time for ANY turn change if output continues, even on replay.
Synthesis confirms publication, not just a changed core timestamp. With saved activity older than reconnect and a
previously idle or unsampled run, service/ticker.rs:1480-1506,1527-1550 maps Running to Working, sees a changed
direct_state and immediately publishes the held advance (:2070-2096). service/status/CONTRACT.md:456-464 says “A turn
still open after those lines keeps the saved time until the agent's next line or a prompt that splits it”, also
CONTRACT/session-status-row.md:897-902. R-R1Z4Y and R-4WQD3 require retaining the saved age until live output or
dispatch, except finished work. Distinguish an actual dispatch or completion from replaying an autonomous start. Include
this case in runtime/tests.rs:5370-5553.

Suggested bucket: other, incorrect age. Narrowed impact after checking
crates/gui/farhelm-gui/src/session_list/status.rs:338,354-379. The time affects the seen comparison, but the dot only
displays at idle, when work ending normally would already count. No spurious visible dot established. Confidence:
confirmed by source only. The later driver implements autonomous starts.

Possible coverage: R-R1Z4Y accepts an old age for an ongoing turn, not resetting it on adoption.

### Related report from codex-4/l8

An old goal still running can look newly active just because the supervisor reconnected.

Review codex-4/l8 at 88d4fd3346988017f7e2ef337539e8392c5fb834 (autonomous start path into shared activity logic)

Confirmed the replay route in crates/farhelm-supervisor/src/direct_agent/runtime.rs:1345-1350,1382-1404. A journaled
turn/started reaches codex.rs:847-848 and codex/input.rs:757-770 with no local submission. It opens a turn without
dispatching a queued message. codex.rs:1474-1478 now reports a turn, so runtime.rs:3499-3501,1423-1428 dates this change
at read time while the run continues. See crates/farhelm-supervisor/src/service/ticker.rs:1480 and
service/status/CONTRACT.md:455-464 (R-R1Z4Y). Neither replay exception applies. Verify by tracing the idle-to-open
transition with live false. Require evidence of queued dispatch for this replay transition and preserve the completion
exception. This is separate from l5's elapsed turn clock.

Suggested bucket: other. Misleading recency after reconnect. Confidence: confirmed from source.

Possible coverage: lifecycle-7 l3 appears to describe the same consequence.

### Related report from agent-4/f2

A Codex agent starting work on its own while disconnected can look newly active on reconnection without sending another
live update.

Review agent-4/f2 at 88d4fd3346988017f7e2ef337539e8392c5fb834 (Codex turn handling, enabled by
ee9bd6df42a48ad3f1bc2115573700fa8a8dc80f, interacting with 88294d2c7d89e7889b108f35f607415c9663df54)

With no pending start, a replayed turn/started notification
(crates/farhelm-supervisor/src/direct_agent/codex.rs:847-848, codex/input.rs:757-770,541) creates a turn without
dispatching a prompt. runtime.rs:1340-1349,1401-1404,1427-1428,3499-3501 counts any changed turn when output remains
open. None to Some thus stamps receipt despite R-R1Z4Y and R-4WQD3 retaining the old time for still-open work.
Distinguish dispatch or completion from observing a preexisting automatic start on replay. This differs from l4, where a
failure changes Some to None. Static analysis only.

Suggested bucket: other, incorrect activity age. Confidence: confirmed by source.

Possible coverage: lifecycle-7 l3 per coordinator description
