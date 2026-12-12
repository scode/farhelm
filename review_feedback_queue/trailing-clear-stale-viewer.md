# A viewer still showing the old transcript can act on the new conversation

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A viewer still showing the old conversation can change settings or clear the new one.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l9`, log line 62, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:867-875,1570-1583,1676-1686`

TLDR: A viewer still showing the old transcript can act on the new conversation. Clear switches the driver and resets
the broadcast sender. It does not revoke input. service/direct_stream.rs:140-155,175-192 sees channel closure
asynchronously after buffered events or a paused send. Until teardown, :234-236,264-266 still routes input via the same
handle. A second clear or a model change from that old attachment is checked against the replacement run state
(acp.rs:2159-2194) and can take effect there if ready.

R-ZE9PQ requires detachment on replacement; R-HCKBW protects takeover only. Bind viewer input to the receiver generation
and reject stale commands under the core lock. Caveat: ordinary prompts after clear intentionally follow the resulting
conversation per R-QHC43, and cancels target the open turn. No claim of arbitrary cross-session access or a wrong
permission answer. Timing dependent, especially with paused output.

Bucket other for redundant clear or wrong setting without established irreversible loss.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61, runtime.rs:1895-1905 changes only the broadcast channel.
service/direct_stream.rs:137-166,174-188 can wait on a paused output before observing closure, while :233-250,267-272
still checks the attachment channel and sender, not the transcript generation.

R-ZE9PQ CONTRACT.md:582-588 requires detachment but does not state it must be synchronous. Thus this is a confirmed
stale-input window, not proof of missing eventual detach.

R-QHC43 CONTRACT/direct-agents.md:230-243 allows later prompts to follow the resulting conversation and the discard to
use the queue at receipt. Narrow the concern to actions tied to old conversation state such as a choice whose ID is
reused. Unlike l14, no delivery of a prior GUI frame after reattachment is required. Unlike restore r5, no approval-ID
collision is asserted. A blanket rejection of all inputs could drop valid later prompts, so preserve their specified
routing.
