# Restart can still resume the old conversation if /clear finishes during detachment

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Restart can resume the old conversation if a clear finishes during detachment. The allowed timing window may cover this.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

R-BPTZ2 describes a brief window. Its detail gives no reason for accepting this particular overlap. I kept the higher
bucket given the possibility of losing the new Restart target. A decision that the cutoff is the initial sample would
settle this.

### Restart can still resume the old conversation if /clear finishes during detachment

Reviewer `clear/l17`, log line 54, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1634-1655`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f, reconciled at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR:
Restart and /clear can overlap. Restart can continue the earlier conversation when the agent finishes clearing after
Restart chose what to carry. In the reviewed service/core/direct_agents.rs:1754-1766,1835-1846,1888, and at tip
crates/farhelm-supervisor/src/service/core/direct_agents.rs:1713-1724,1756-1769 the unnamed restart checks one coherent
carried_run against its target before awaiting detach. service/core.rs:14099-14123 awaits the attachment lock and
forwarder. Until close the old runtime can process session/new. If no durable capture intervenes, :1835-1862 accepts the
unchanged store basis and :1889-1894 uses the old ID with its own old transcript. No mixed transcript or ignored
mismatch at snapshot is established. No evidence of a clear completed before the decision being bypassed by this route.
Separate from restore r2 (stopping a new turn without consent) and r4 (held prompts).

Confidence confirmed for source ordering only, likely for overlap under the stated timing, disputed whether a defect. No
execution.

Bucket highest for potential wrong-conversation resume (CONTRACT/agent-integration.md R-RW2D3:208-210).

possible_cover R-BPTZ2 CONTRACT/sessions-restart.md:69-70 explicitly allows Restart to resume the previous conversation
“within a brief window, and Farhelm may then keep following it (accepted).” R-3XDE5:160-164 recognizes this gap.

Detail :322-327 “Replaced means by clicking, `/clear` in the agent, or similar. Farhelm then continues with the
conversation Restart resumed instead of the one the agent had switched to.” This overlap fits that timing in substance,
but the detail gives no reason for accepting the gap.

R-BQ832 crates/farhelm-supervisor/src/direct_agent/INTERNALS.md:137-147 protects a mismatch at carry, R-K32D7:207-215
expressly says “at decision time”. Neither clearly mandates rechecking after carry. Treat as timing ambiguity for
independent review, not an established breach. proposed_drop false under the explicit detail-and-reason requirement. If
a later cutoff is required, freeze the runtime at the carry comparison before detaching or revalidate with close.

### Restart can still resume the old conversation if /clear finishes during detachment

Reviewer `queue/clear-l17`, log line 56, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1634-1655`

Cross-group synthesis of clear:l17. Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f. TLDR An unnamed Restart
already in progress can resume the conversation sampled before a concurrent clear finishes.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61
crates/farhelm-supervisor/src/service/core/direct_agents.rs:367-410,1756-1769 compares a coherent ID/transcript pair,
then awaits detachment (service/core.rs:14099-14123) before close. If the agent names a new conversation in that
interval and the new durable capture does not intervene, :1835-1848,1889-1895 can use the previous capture and matching
old transcript. No evidence the pair is mixed, or a switch preceding that check escapes it.

R-BQ832 direct_agent/INTERNALS.md:143-147 requires refusal “when the runtime's conversation is not the one it would
resume” but does not specify a later check.

Check whether that sample is the intended cutoff; if not, freeze/revalidate at closure.

Bucket highest for wrong-conversation exposure per CONTRACT/agent-integration.md:208-210, severity conditional on this
counting as unintended.

Confidence likely for a defect, missing premise is that the guard must extend beyond the carry sample, not the existence
of the timing window. Source only.

possible_cover strong: CONTRACT/sessions-restart.md:69-70 R-BPTZ2 says “Restart may resume the previous conversation
within a brief window, and Farhelm may then keep following it (accepted).” Detail :324-325 says “Replaced means by
clicking, `/clear` in the agent, or similar. Farhelm then continues with the conversation Restart resumed instead of the
one the agent had switched to.” R-75ND8:152-153 and R-3XDE5:163-164 explicitly call this an accepted gap. This
concurrent switch is within that window, not an established violation of the general tracking guarantee. No detail
explains why the specific ACP refusal may be bypassed after the sample, so proposed_drop false under the instructed
acceptance test. Distinct from restore:r2, whose new work under the same ID is outside this time allowance, and r4,
which loses held input. No change to sibling log. The sibling revision now also treats this as a timing ambiguity.

R-K32D7 supervisor direct_agent/INTERNALS.md:207-215 explicitly says “Restart also commits at decision time” and
describes claim-time rereading. That supports a cutoff at decision rather than detachment. The R-BQ832:143-147 mismatch
in a clear finishing after decision-time capture is checked at carry. A coherent pair followed by a later change is not
established to violate either specific rule. Retain conditional highest for independent review only, possible_cover
R-BPTZ2 as above, proposed_drop false. This is one cross-reference, not another issue.
