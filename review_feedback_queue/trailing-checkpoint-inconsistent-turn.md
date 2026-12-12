# An inconsistent host checkpoint can panic the debug session task on subsequent output

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

An inconsistent saved session can interrupt recovery in debug builds or replace a turn unexpectedly in release builds.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s11`, log line 109, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1490-1492`

TLDR A corrupt saved session can panic the debug supervisor’s session task after adoption. In release it can treat a
turn that cannot accept another prompt as finished.

Details acp.rs:185-205,588-676 validates list sizes and stream fields but not the combination of active turn, startup
requests and startup steps. A restored outstanding startup mode change can complete (:1715-1744), reaching a remaining
startup prompt (:1017-1023,1042-49) despite an active turn with mid_turn_open false. New assertion :1491 fails, or when
disabled :1492 supersedes the turn anyway.

R-HADPJ supervisor direct_agent/CONTRACT.md tip:304-310 “a malformed, truncated or hostile blob is refused without a
panic”. Reject inconsistent phase, turn and outstanding-call combinations on restore.

Check adoption and first subsequent transition, not just decode.

Bucket other. Confirmed conditional on malformed saved state and debug assertions for panic. No legitimate checkpoint
writer shown to make such state, no security crossing established.

possible_cover none, proposed_drop false. Synthesis f677bd92fbe8e8a2e05117c293808c31e9ce5f61. This input is the tagged
agent host's opaque in-memory checkpoint, not an agent STDOUT update or a saved desktop file.
crates/agent-host/CONTRACT.md:409-414,445-457,492-495 and src/journal.rs:274-291,358-368 store and return one blob. The
ordinary writer in runtime.rs:1370-1376 saves the driver's state. acp.rs:944-949,1055-1087,1633-1635,2266-2289 prevents
normal startup from simultaneously accepting an active turn and retaining launch steps. No normal producer of this
inconsistent state identified.

R-HADPJ nevertheless expressly requires protection from malformed state. runtime.rs:2125-2147,2165-2186 accepts a
matching host and guards decode/restore with a task join. acp.rs:621-715 does not reject the inconsistent combination. A
later matching reply from live or journaled agent output runs outside that join (runtime.rs:2357-2363,545-569,2299-2302,
acp.rs:2235-2246,1805-1834,1080-1087,1580-1583). With assertions, the task can unwind holding the state lock. With them
off it supersedes the recorded turn locally, sends the stored prompt and ignores the former reply. No actual process
termination established. The normal Unusable recovery (runtime.rs:1953-1964) is missed. Re-adoption of the same blob and
reply could repeat the fault until a reader rejects that combination. Other, confirmed defensive validation gap only.
proposed_drop false, possible_cover none. Additional tip citations:
crates/farhelm-supervisor/src/direct_agent.rs:113-125 seeds a fresh driver on launch and :74-94 checks the protocol and
hands the saved driver to AcpDriver::restore. runtime.rs:1663-1682 spawns the session task, :583-590 feeds the line.
acp.rs:2170-2173 leaves restored Configuring state intact. No claim of a supervisor-wide crash. Interface synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. clear/l34 and s11 share the missing validation of restored startup steps
(acp.rs:622-715,1055-1088). A normal clear constructs only a guarded mode step and carried settings at :1417-1434. An
inconsistent clear can replay a launch prompt without any active turn. The assertion at :1580-1583 specifically requires
an already active turn that cannot accept another prompt. Rejecting only launch steps in Clearing addresses l34 but
leaves an inconsistent Configuring record as in s11. No new normal producer or change of severity, proposed_drop false.
