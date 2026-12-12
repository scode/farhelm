# After /clear viewers can see the old model and effort even when the new agent rejected them

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A fresh conversation can still show model and effort choices the agent rejected.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l4`, log line 61, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1259-1284,1689-1700`

TLDR: After /clear viewers can see the old model and effort even when the new agent rejected them. If session/new lacks
configOptions, metadata still advertises the previous conversation's current values, even for unrelated options. The
Carry unknown flag forces requests but never marks viewer state unknown. SetConfig refusal only warns, so even after
refusal the next snapshot and next clear use unconfirmed values. A gap at 1354-1375 also leaves stale values.
R-A6JEC/R-BWGME promise carry where available and the agent's own otherwise, with warning, not that the old value is
known. Keep fallback choices separate from confirmed current metadata or invalidate stale options on rejection/gap, and
check both snapshot and next carry. Actual agent defaults could coincide. No evidence of security impact.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:1387-1415,1424-1430 retains stale options when the list is absent,
and :1867-1879 only warns on refusal. crates/gui/farhelm-gui/src/direct_agent/view.rs:3150-3164 reads that
option.current as the current setting.

R-A6JEC CONTRACT.md:425-433 permits sending a previously reported choice when no new list is available, not asserting it
succeeded. Distinguish slash l14's contract wording from the stale value here, and l19's missing currentValue within a
supplied list. No assertion of incorrect billing or confidential disclosure.
