# Restart silently loses prompts held during /clear setup

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Restart during setup after a clear can silently lose submitted prompts.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `restore/r4`, log line 47, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1754-1767,1887-1893`

TLDR A prompt typed after /clear can appear as waiting at the agent, then disappear permanently if Restart is used while
setup is still pending.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
crates/farhelm-supervisor/src/direct_agent/acp.rs:2260-2288,2491-2510 queues during Clearing while reporting Ready. The
new ID forces reattachment at acp.rs:1397-1434 before the setting replies. runtime.rs:1341-1355 lists held prompts
separately from the transcript. crates/gui/farhelm-gui/src/direct_agent/view.rs:1154-1166,1225-1227 takes the pending
send and forgets it when the snapshot shows it held. A restart now sees idle and the correct captured ID.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1861-1874 copies only history, not queued input, to
service/core/direct_agents.rs:1756-1769,1889-1895. The old host is replaced and the new snapshot replaces held rows
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:290). No echo, editable text or loss notice remains. Consider
refusing restart until clear and queued delivery settle, or deliberately account for unsent work on restart.

Check the held snapshot then a restart before the mode reply.

Bucket highest due to irreversible loss of arbitrary submitted prompt text, which can be substantial.

Confidence source confirmed. Caveat attachment files remain and the prompt must already have settled as held.

R-BWGME crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:525-526 says it “waits and goes to whichever conversation
the clear leaves, unless another clear discards it or the run fails”. R-650Q4:342-349 says host shutdown at Restart
drops unwritten input, describing messages to stdin, not silence on held prompts.

R-A70GF crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:98-109 discusses notice for waiting prompts dropped on end.

possible_cover R-650Q4 and R-ZHVGQ permit stopping idle runs, neither expressly accepts silent loss of a settled held
prompt. proposed_drop false. At the reviewed commit see direct_agent/acp.rs:1269-1288,2074-2100,2301-2307,
direct_agent/runtime.rs:1120-1134,1640-1653 and crates/gui/farhelm-gui/src/direct_agent/view.rs:942-954. The new run
gets no initial prompt and only the carried transcript at service/core/direct_agents.rs:1887-1893. Synthesis: a user
submits after /clear while session/new is outstanding and the prior attachment is still live.

At tip GUI view.rs:1369-1378,1407-1437,1539-1551 sends and removes the local item since the phase is still Ready and no
held rows are yet visible. The opening succeeds, forcing reattach before the setting reply (supervisor
direct_agent/CONTRACT.md:525-532 R-BWGME). That snapshot settles the send. Ordinary Restart while settings still wait
then detaches without an Exited event (service/core.rs:14099-14123). Even history at GUI view.rs:1814-1820 has no
independent copy. Distinct from ready/r13 (view destruction loses a local queue), ready/r15 (local queue survives and is
sent after a named restart), and queue/q5 (connection rollback suppresses a warning). This is a held supervisor prompt,
with neither view destruction nor a host connection fault required. Keep highest for lost submitted work. proposed_drop
false. R-A70GF:98-109 distinguishes an already settled held prompt (“it was delivered”) from one that never went. Its
notice clause alone does not prove a duty to name this held prompt after Restart. R-BWGME:525-526 promises delivery
except for a further clear or run failure. Neither occurred here. The established loss and absent warning stand, but
exact notice policy for deliberate Restart is ambiguous.

possible_cover R-A70GF:99-101 explicitly recognizes dropping held work at agent end without expressly accepting silent
loss on Restart or giving a reason. proposed_drop false.
