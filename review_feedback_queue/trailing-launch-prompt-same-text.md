# A launch prompt can hide a different waiting prompt with matching text

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A launch prompt can hide a different waiting prompt with the same text.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r2`, log line 49, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:332-344,476-479`

TLDR The desktop can stop showing a prompt waiting at the agent even though the supervisor still holds it, including
when it has different attached files.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:906-911,1042-1049 sends the initial prompt separately before
draining the queue at :1550. Other clients may queue during startup (:2170-2198,2417-2426). A pending permission
accepted at :1835-1849,1915-1918 prevents the open launch turn taking the queued prompt even on Antigravity
(:1530-1545). An attached desktop whose starting snapshot includes that held prompt consumes the equal-text launch echo
on TurnStarted at crates/gui/farhelm-gui/src/direct_agent/transcript.rs:332-344,381-387,476-479. This violates
INTERNALS.md R-89Q4W:91-95 “each leaves the held list when its UserPrompt comes”. :334-340 calls this an “Accepted gap”
only in code. No rule detail accepts it. For a between-turn driver it can also free the queue before the next held turn
arrives. Give the viewer a held-list refresh or explicit provenance and compare attachments.

Check a launch with the same text as a held prompt and a pending request.

Bucket other, confirmed source-level protocol case. Caveat: requires a startup send from another client or carried
queue, not a fresh submit from this desktop. Normal Antigravity drains promptly without pending requests.

possible_cover code comment only, proposed_drop false. Synthesis narrows desktop reachability.
CONTRACT/helm-connection.md R-3CSGD:302-305 rules out assuming another simultaneous UI. There is a source path through
an inherited queue: in base c077ca07355ee7dc386d6da49e49b9c09bb02aa8 GUI direct_agent/view.rs:1134-1150 does not require
Ready. Supervisor direct_agent/acp.rs:1531-1550 queues while starting and :475,501 validates saved prompts. For a
checkpoint after opening but before the last configuration reply, tip acp.rs:905-909,944-949,1080-1087,1620-1646 can
keep the restored between-turn mode, start the launch prompt and retain the queued one. A viewer attached first sees
both as one by GUI transcript.rs:338-341,379-387,473-479.

R-89Q4W GUI INTERNALS.md:97-106 explicitly requires held items to leave on their own echo. The practical consequence
established is an inaccurate held list. The running turn or request may independently block the local queue, so
premature flushing is not assumed. No claim about a shipped upgrade pair, or about an agent sending surprise requests
during setup.

Bucket other, conditional legacy/protocol route, source only.

possible_cover code-only comment at transcript.rs:333-337, proposed_drop false. Additional source check: base supervisor
direct_agent/runtime.rs:1908-1925,1050-1057 checkpoints dirty driver state even absent a new outbound prompt. Tip
direct_agent/acp.rs:621-669 restores the queue, :2501-2510 projects it, and
crates/farhelm-proto/src/direct_agent.rs:419-420 defaults missing mid_turn_prompts to false. This is specific to a saved
configuration step, since an earlier Opening checkpoint would still run the new assignment at acp.rs:909.
