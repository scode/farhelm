# The viewer stream can split a prompt and its turn with a refusal

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A refusal can separate the launch prompt from its turn on the viewer stream.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### The viewer stream can split a prompt and its turn with a refusal

Reviewer `restore/r7`, log line 44, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/service/direct_stream.rs:138-163`

Reviewed commit 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf, refining startup phase in
74a9e325c794b4e56ff7cc3c38e36343b2642878, ordering relied on by 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf and
453f7e5eeff9b78ed802ad2599ef2cdb984493b8, line refs at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR A warning can make
a viewer mistake a prompt sent during startup for old history, leaving a stale queue row or losing an interrupt.
crates/farhelm-proto/src/direct_agent/CONTRACT.md:115-127 R-6A50T says “directly followed by its turn’s `TurnStarted`,
with no event between them”. crates/farhelm-supervisor/src/direct_agent/acp.rs:1597-1601 produces adjacent events. But
service/direct_stream.rs:137-163 selects anew between broadcasts and independent warnings on every message, including
after UserPrompt. DirectInput::send at 241-250 queues e.g. a refusal of a setting while starting (acp.rs:2351-2354). The
next selected item can be that warning before TurnStarted.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:352-354,379-385 takes the pending text on the next output, and
view.rs:1081-1084 consumes a pending interrupt on that output too. The runtime tests stop before the multiplexing
sender. Serialize refusals into the same ordered stream or deliver each pair as one ordered unit at the forwarder.

Check both queues ready at the sender.

Bucket other, source confirmed wire contract violation, caveat desktop built-ins normally refuse locally during startup
(view.rs:2011-2012), so no assertion of a common shipped desktop trigger.

possible_cover none, R-HCKBW permits dropping excess warnings, not reordering adjacency. proposed_drop false. The select
and refusal route already exist at 74a9e325c794b4e56ff7cc3c38e36343b2642878:138-163,242-250. The stricter adjacency
contract landed in the follow-up, as confirmed by the history of R-6A50T. Synthesis at tip: same forwarder issue as
ready/r1 and send/s4, with separate consumers.

R-1RGP7 is the limit referenced by the refusal path service/direct_stream.rs:245-250.

R-DBDAA crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:132-136 requires the viewer to consume a pending press on a
warning, so no separate faulty client behavior is claimed. Keep other for the protocol defect. The ordinary desktop
route to a refusal during startup and downstream loss remain unestablished. proposed_drop false.

### A viewer warning can split the launch prompt from its turn start

Reviewer `send/s4`, log line 53, reviewed `453f7e5eeff9b78ed802ad2599ef2cdb984493b8`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1081-1084,1117-1121`

TLDR A warning can make an interrupt pressed on the launch prompt do nothing, and leave a prompt that already went out
listed as waiting.

Details: crates/farhelm-supervisor/src/service/direct_stream.rs:137-163,241-246 selects independently between viewer
refusals and events on every message. A pending refusal can win between UserPrompt and TurnStarted, contrary to
crates/farhelm-proto/src/direct_agent/CONTRACT.md:115-127 R-6A50T “with no event between them”. The GUI explicitly
consumes the key on that warning (view.rs:1081-84, direct_agent/tests.rs:961-984
intervening_output_consumes_a_startup_interrupt). transcript.rs:354,382-385,477-479 also needs adjacency to settle a
startup held prompt, so if a held row is present view.rs:1369-1377 can keep later prompts waiting. Fix at sender by
ordering refusal delivery outside prompt/start pairs.

Check simultaneous ready refusal and launch events.

Bucket other, confirmed source-level ordering contract mismatch, no evidence ordinary UI reliably generates a startup
refusal or has a held launch prompt.

possible_cover R-DBDAA GUI direct_agent/INTERNALS.md:132-136 “Another prompt, a warning or a phase change consumes it
without sending” explicitly specifies safe viewer fallback, not permission for the server to break R-6A50T.
proposed_drop false. Synthesis f677bd92fbe8e8a2e05117c293808c31e9ce5f61: same sender defect as restore/r7 and ready/r1.
The early key consuming a warning is required by R-DBDAA, not independently a GUI defect. A server refusal need not come
from a startup slash command (view.rs:2011-2014 actually refuses those locally). An agent can ask during startup
(acp.rs:1921-1939,2005-2008). A viewer can answer a shown question while starting (view.rs:1612-1625,1632-1666), even if
the server has already emitted its launch pair and observed exit before that answer arrives (runtime.rs:797-800). That
answer generates the separate refusal while the output task can still have both launch events buffered
(runtime.rs:1895-1905, service/direct_stream.rs:137-163,241-249). In this example no live work remains to cancel. The
server ordering violation is established. The lost useful interrupt and stranded held row are conditional on a live
case, not demonstrated in ordinary desktop use. Other retained, possible_cover same root in restore/r7 and ready/r1,
proposed_drop false.

### An input warning can split a prompt from its turn

Reviewer `ready/r1`, log line 44, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/service/direct_stream.rs:138-163`

TLDR A viewer can miss the signal that a waiting prompt went through, leaving later prompts stuck until reconnection.

Details: crates/farhelm-proto/src/direct_agent/CONTRACT.md R-6A50T promises “directly followed by its turn's
`TurnStarted`, with no event between them”. crates/farhelm-supervisor/src/direct_agent/acp.rs:1507-1511 emits the pair,
but service/direct_stream.rs:138-163 independently selects a refusal from :242-251 between ANY two broadcasts. A valid
prompt followed quickly by a refused built-in (acp.rs:2261-2270) can thus arrive as prompt, warning, turn. During
startup a protocol client with a held prompt and an independently rejected input can receive that sequence before Ready.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:353-355,380-388,476-479 consumes settling on the very next event
and skips removing the held prompt, keeping view.rs:1312-1324 shut. Preserve pairs through the sender or explicitly
allow unrelated viewer warnings and ignore them in the consumer.

Check ordering with simultaneous buffered events and refusal.

Bucket other, confirmed protocol violation by source. Caveat: stock desktop gates startup submits/settings, so no claim
of common desktop stalls or data loss.

possible_cover R-1RGP7 allows dropping excess refusals, not breaking adjacency. proposed_drop false. No runtime
observation. Synthesis: same defect as restore r7 and send s4.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 service/direct_stream.rs:138-163,241-251 can select a refusal between the
broadcasts from direct_agent/acp.rs:1593-1601. The viewer can send a prompt and then /clear during a turn (GUI
view.rs:1416-1438,2012-2049), refused with no held work (acp.rs:1226-1260). This establishes adjacency loss as an
allowed interleaving with ordinary desktop input. A ready-phase warning does not itself break held settlement. The
additional startup consequences are conditional: transcript.rs:353-355,379-387,473-479 consumes the pending match, and
view.rs:1081-1084,1596-1607 consumes the early interrupt if the warning is next.

R-DBDAA GUI INTERNALS.md:123-136 requires the immediate next event. No demonstrated ordinary desktop startup refusal in
that gap.

Bucket other for the protocol breach, not claiming a reproduced interrupt loss.

possible_cover none beyond the limits above, proposed_drop false.
