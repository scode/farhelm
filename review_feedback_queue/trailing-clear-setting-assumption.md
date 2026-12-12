# An omitted current setting can silently change the model or effort on /clear

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

When the agent omits the current value, clearing can silently select the first model or effort.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l19`, log line 43, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1259-1268,1277-1299,2595-2601,2678-2680`

TLDR: An omitted current setting can silently change the model or effort on /clear. Existing config_options substitutes
the first choice for a missing currentValue. The new carry path uses that display fallback as a confirmed value, both
for which setting to send and for whether the new conversation already has it. With options present but currentValue
missing, it can skip a required change or explicitly select a model the old conversation never reported.

R-A6JEC calls for carrying the ID the old conversation reported. Keep unknown separate for each setting and avoid
assuming a current choice. Requires incomplete agent metadata, not known to occur with the shipped agent; related to l4
but does not require rejection.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.
