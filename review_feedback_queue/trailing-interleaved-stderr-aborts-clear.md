# An earlier error can abort a conversation clear

Reviewed commit: 24177c057fedfea17ac33bf18eec9c4e53578356

## TLDR

After reconnecting, Farhelm can abandon a clear because of output damaged before the agent received the request. Prompts
held by the agent can then go to the old conversation.

## Details

Failed-clear-sends-waiting-prompt treats actual refusal or a bad reply. Here stderr advances the estimate and a
pre-delivery line wrongly aborts the clear. Later fix to viewer prompt routing limits that consequence. Agent prompts
still follow the surviving conversation and the false abort remains. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-BWGME: A fresh conversation in the running agent).

### Evidence at the reviewed revision

Failed-clear-sends-waiting-prompt treats actual refusal or a bad reply. Here stderr advances the estimate and a
pre-delivery line wrongly aborts the clear. Later fix to viewer prompt routing limits that consequence. Agent prompts
still follow the surviving conversation and the false abort remains. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-BWGME: A fresh conversation in the running agent).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l6` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1084`.

Source only. crates/agent-host/CONTRACT.md:201-204,648-650 gives both pipes one offset.
crates/farhelm-supervisor/src/direct_agent/runtime.rs:2139-2142 records the end of output known to predate an inherited
unwritten request. Corrected unsent call line. Synthesis checked crates/agent-host/src/host.rs:462-482,707-739 which
reads both outputs even when writes are blocked. runtime.rs:4623-4655,4774-4796 applies journal and live events before
the next inherited input settlement. With a partial stdout line at that boundary, stderr after the sample and then the
rest of the damaged line before delivery, lines 1077-1084 subtract only stdout bytes. Enough stderr advances the
estimated start beyond that boundary. At 1101,1137,1249-1255,402 the clear no longer counts as unsent. acp.rs:5646-5653
abandons it and releases the queue. Trace the split record through reconcile and on_stdout. Preserve evidence that a
partial line already existed at adoption, or track its real first byte separately across pipe records. This differs from
l7, where the line actually follows delivery.

Suggested bucket: high for misdirected context and a failed clear. No established data loss.

Confidence: confirmed by source given interleaving, not observed.

Possible cover: runtime.rs:327-331 notes the approximation for overlong lines. R-BWGME at CONTRACT.md:1739-1745 does not
accept it. The new damaged-line path inherits it.

Proposed drop: none
