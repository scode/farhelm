# An incomplete mode reply can release Guarded prompts without confirming the switch

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A malformed mode reply can release queued prompts without confirmation that Guarded mode took effect.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l11`, log line 60, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:2051-2060,1627-1655,985-996`

TLDR: An incomplete mode reply can release Guarded prompts without confirming the switch. The clear path (1286-1292,
1050-1058) newly relies on existing response decoding where a matching ID with neither result nor error is Ok(Null).
Even if the new conversation opened unrestricted, the handler records the requested asking mode, advances setup and
sends held prompts. This is not confirmation under R-3CZP5 and R-GB1W8 says nonprotocol output is skipped. Require a
valid successful response for a safety-sensitive switch, otherwise fail closed when not already asking. Conditional on a
malformed agent reply, no claim about vendor frequency or behavior. Existing parser issue also affects startup.

Bucket highest.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:2194-2216,2235-2246 accepts a methodless object matching the numeric
pending ID without either reply field. :1805-1834 records success from that alone, :1060-1073 releases the queue.
CONTRACT.md R-GB1W8:458-462 says “Output on the protocol stream that is not a protocol message is noticed a few times
and otherwise skipped.” R-3CZP5:482-496 requires Guarded before proceeding. The security consequence scored here is the
driver's positive confirmation without protocol evidence, a shipped input-validation decision. Agent-side execution
under a different mode is conditional and unobserved. Unlike l3, there need be no reported switch after setup begins.
