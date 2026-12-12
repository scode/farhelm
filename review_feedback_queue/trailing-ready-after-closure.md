# The desktop can announce readiness for the first time after the protocol stream has closed

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

The editor can announce Ready and release queued work after the agent has already stopped accepting prompts.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r38`, log line 101, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:674-688,784-787,981,1250-1256`

TLDR The agent can go from starting to green “ready” after it has already stopped taking input. A prompt waiting locally
then leaves the queue and is refused immediately. Reviewed crates/farhelm-supervisor/src/direct_agent/runtime.rs:674-688
sets stdout_closed before processing a final line without a newline. :981,1250-1256 reports Ready when that line
completes setup, while :784-787 rejects input. At pinned f677bd92fbe8e8a2e05117c293808c31e9ce5f61
runtime.rs:271-276,687-701,583-591 process that line, acp.rs:893-921,1060-1073 finishes setup when there is no further
step or launch prompt. runtime.rs:1055-1057,1095-1100,1326-1332,2252-2269,2373-2376 publishes Ready before the grace
runs out. :529-531,797-800,1791-1804 refuse viewer input immediately. GUI
direct_agent/view.rs:1044-1058,1369-1377,1416-1437,2741-2744 releases the waiting prompt and shows the green header.
CONTRACT/direct-agents.md R-0STE1:119-125 says “once it takes prompts”. Separate the known unavailability of input from
deciding whether this was an ordinary exit. Keep the queue closed on this path and check a final successful opening line
terminated by EOF, with the process alive through grace.

Bucket other. Confirmed conditional path by source only, no claim about installed agents or silent loss.

possible_cover supervisor CONTRACT.md R-8SQ2T:272-274 justifies waiting five seconds before classifying an Error.
R-ZE9PQ:590-597 and runtime/tests.rs:2081-2099 keep an already-ready phase until the grace expires. They do not address
newly signalling that the agent can now take work when it already refuses it. GUI R-A70GF:111-112 covers the generic
sending state after refusal. Distinct from r20 after expiry and r21 discarded handshake. proposed_drop false. Source
cross-check: crates/agent-host/src/host.rs:682 and journal.rs:413 send StreamClosed,
crates/farhelm-supervisor/src/hosts/agent_client.rs:632-633 forwards it.

At tip acp.rs:1731,944-949 connects a successful new-session response to next_startup_step. Reviewed GUI
direct_agent/view.rs:1008-1022,1314-1322,1361-1382,2592-2621 consumes this phase to release the queue and display
readiness, CONTRACT/direct-agents.md:112-117. Only the final response without a newline is needed here. The five seconds
are a grace for process exit, not a period when on_input can accept anything.
