# The fake agent reuses the resumed conversation ID on the first /clear after Restart

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

The fake agent can reuse the resumed conversation ID after a clear, masking a failure to change conversations.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l2`, log line 21, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-fixtures/src/fake_acp.rs:284-305`

TLDR: The fake agent reuses the resumed conversation ID on the first /clear after Restart. session/load and
session/resume set self.session without advancing sessions_opened. A new fixture process resuming its configured
--session-id then returns that same ID on the first new request, after resetting settings. The driver correctly rejects
this at acp.rs:1238-1245 under R-BWGME. Existing e2e at tip crates/farhelm/tests/e2e/direct_agents.rs:633-718 covers
clear then Restart only. Avoid IDs used by resume/load as well as session/new and cover the reverse order. Fixture only,
not evidence of a vendor failure.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.
