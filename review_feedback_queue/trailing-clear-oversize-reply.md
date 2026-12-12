# A discarded oversized /clear reply can leave the session idle but unable to send prompts

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

An oversized reply to a clear can leave an apparently idle session unable to send prompts.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l12`, log line 66, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:489-505`

TLDR: A discarded oversized /clear reply can leave the session idle but unable to send prompts. A stdout line over
MAX_PARTIAL (checkpoint.rs:85 at tip, 4 MiB) is dropped with a notice only. A large session/new or config answer never
reaches acp.rs:1530-1536, so Phase::Clearing and the pending RPC remain in the checkpoint. Further clears see 'already
being started' at 1154 and prompts wait indefinitely. Neither the gap recovery at 2223-2227 nor broken-input handling
sees this loss.

R-BWGME requires recovery on lost output. Consider routing definite overlength loss through clear recovery with ordering
preserved, or a bounded wait with Guarded fail-closed semantics. No evidence of normal reply sizes this large, requires
an oversized response.

Bucket high.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 runtime.rs:230-245,255-266,555-569 confirms the case of a completely dropped
oversized reply (unlike l7). acp.rs:1230,1254-1298,1708-1714,2264-2287,2407-2413 leaves an unanswered opening or setup
pending. A further clear can discard held work without unblocking new conversations.

R-BWGME CONTRACT.md:543-548 names lost output by reference to R-2G0T3:371-377 which describes journal gaps specifically.
Indefinite waiting is the product issue. Whether the same recovery is required by that wording for an oversized message
is less clear.
