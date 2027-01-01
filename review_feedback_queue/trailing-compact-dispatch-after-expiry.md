# An expired Compact can still be dispatched while host output remains unread

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After a supervisor outage a long-expired request can start summarizing the conversation and spend tokens even as Farhelm
gives up on the session.

## Details

Review report compact-2/l2 on ce7c5b574033db91dae78725839a75b042344618

Trace a saved Codex Compact which the host never accepted. In
crates/farhelm-supervisor/src/direct_agent/runtime.rs:3432-3454 it becomes unassigned again. Replay can accumulate
protocol replies behind it (codex/requests.rs:661, R-GB1W8). Once the next step no longer fits
(runtime.rs:1199-1203,1346, codex.rs:1699-1705), replay defers. Even if the original deadline has passed,
runtime.rs:7308-7309,7395-7414 skips deadline settlement and flushes. runtime.rs:7680-7708 assigns and sends the head
because take_input at 7751-7758 uses driver_deadline_ms, which returns None precisely for deferred output or
insufficient room (1148-1159). Neither condition means the deadline is still in the future. After draining,
codex.rs:1131-1140 can then fail the session. The existing overdue_compact_never_reaches_handoff test has room and no
unread output. Check the original operation deadline independently at handoff. Retire an expired never-handed-off write
locally and reassign the suffix so deferral can drain without deadlock. Preserve replay priority for already handed-off
work.

Synthesis revision: There is a second path without a full backlog. An earlier inherited write can hold the connection
until a poll sees input drained. crates/farhelm-supervisor/src/hosts/agent_client.rs:169-177,365-385 permits sending
then, even when that Info reply precedes output it counted (crates/agent-host/CONTRACT.md R-BEYC2).
runtime.rs:7443-7449,7488-7498,7585,3476 records known_end. Until that output arrives, runtime.rs:1096-1098,1148-1159
hides the deadline. If the deadline passes during that poll, the next loop skips settlement and can send the already
assigned Compact in flush before reading another event. The existing test at runtime/tests.rs:5197 explicitly requires a
visible deadline, so cannot distinguish these cases. A check for known unread output alone should let the loop consume
events without spinning on send_now (runtime.rs:7465-7467).

Suggested bucket: other, rare delayed dispatch and misleading timeout. Confidence: likely. The source permits this
order, but the volume of agent requests needed for deferral in a real idle session and the timing of the poll relative
to expiry are unverified.

Possible cover: R-PS4ZX requires draining while deferred but does not authorize expired dispatch. R-650Q4, R-BED4Q.

Proposed drop: none
