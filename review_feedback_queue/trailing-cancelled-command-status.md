# An older carried command can still show running after the turn was cancelled

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

After many tool calls, a cancelled background command can still appear to be running.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s6`, log line 56, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1564-1572,2034-2038`

TLDR In long sequences of overlapping commands, the transcript may still mark a command running after cancellation.

Details acp.rs:1490-1493,1564-1572 deliberately carry the open list across superseded turns to fulfill R-S4ME6. At the
257th simultaneous uncompleted call, acp.rs:149-151,2034-2038 silently drops the oldest ID. Without a separate final
update from the agent, cancellation or termination now gives only the remaining calls ToolCallFinished. At the reviewed
commit crates/gui/farhelm-gui/src/direct_agent/transcript.rs:333,375,644,784 and at tip the same file at
412-425,442-449,487-496,924-926,1075-1079 only that event resolves a retained row.

R-7SXR6 CONTRACT/harness-antigravity.md:229-231 “Cancelling the turn, with Escape or Ctrl+C, also ends those commands.”
Check two groups under 256 cumulatively over 256 and cancellation without updates. Surface overflow as unknown or use
explicit final cleanup bounded to retained calls.

Bucket other. Confirmed source, no evidence of this many calls in ordinary usage. The limit predates this patch but the
cross-turn route is new.

possible_cover R-VVYHG bounds history, no exception for stale retained live rows. proposed_drop false. Synthesis
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: acp.rs:153,1580-1583,1654-1662,2131-2137 and GUI
transcript.rs:924-926,1075-1079 still exhibit the route.

R-9AFFA GUI direct_agent/INTERNALS.md:32-34 allows 8192 items and 2 MiB, so 257 small distinct retained rows can
coexist. A real final update still resolves even an evicted ID via acp.rs:2146-2148. The cancellation fallback tested at
acp/tests.rs:1754-1775 is the affected case.

R-VVYHG CONTRACT/direct-agents.md:61,283 concerns lost transcript output, not silent omission of a synthetic finish.
Confirmed conditional display error only, other, proposed_drop false.
