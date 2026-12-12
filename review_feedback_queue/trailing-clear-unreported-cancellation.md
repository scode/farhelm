# A permission request cancelled during /clear can go unreported

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A clear can erase the warning that a permission request was automatically cancelled.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l28`, log line 87, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location —
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1756-1774,2437-2449,1281 and runtime.rs:489-505,867-875,1676-1686`

TLDR: A question the agent asks while /clear is opening can be cancelled without the user ever receiving the warning.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:1933-1953,2626-2636 produces a cancel and a warning. Host output can
contain multiple lines (crates/agent-host/CONTRACT.md:498-501). runtime.rs:2357-2363,555-569 processes them under one
lock. The warning goes into the transcript and unpublished events (:1076-1079). When the next line in that same record
successfully opens the conversation, :994-1001 replaces the transcript, :2023-2027,1899-1903 drops all unpublished
events on reset. No viewer can have seen that warning. acp/tests.rs:2804-2836 checks only driver notices before the
opening reply.

R-BWGME direct_agent/CONTRACT.md:534-536 requires “answered cancelled at once with a warning, never shown”. Keep the
cancellation itself. Provide a fresh generic warning about cancellations that were never published, without transferring
any old question text.

Bucket other.

Confidence confirmed from source under coalesced delivery, no observed execution or approval granted. Distinct from
recovery l16, no disconnect required.

possible_cover R-BWGME:528-529 retains only discard counts from prior conversation events, not an explicit reason to
suppress an undelivered warning. proposed_drop false.
