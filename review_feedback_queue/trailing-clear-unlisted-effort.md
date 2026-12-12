# A second clear can skip the previously confirmed effort and blame the new conversation

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A second clear can skip your confirmed effort setting and incorrectly blame the new conversation.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l36`, log line 116, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1014-1028,1259-1303,2659-2686`

TLDR: An effort the agent confirmed after one /clear can be skipped on the next one, with a warning that the new
conversation does not offer it even though the agent has said nothing about that.

Details at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:3195-3236
explicitly accepts a current ID absent from the choice list. acp.rs:2774-2806 and
crates/farhelm-proto/src/direct_agent.rs:637-647 retain that state. :1387-1408,1424-1434 carries this exact ID and keeps
old options when the next opening returns no configuration. :2867-2874 disables the current-ID branch while unknown,
then requires a listed choice in the OLD options. :1093-1108 warns that the NEW conversation does not offer the effort
and skips the request entirely.

R-A6JEC direct_agent/CONTRACT.md:425-430 requires applying the reported current choice when the new settings are
unknown. R-BWGME:532-533 allows fallback when unavailable. No missing current ID (l19), long list (l25), multiple
options (l26), or setting response (l30) required. Retain the old setting ID with the reported current value for use
until fresh options are known. Extend the current-but-unlisted test through another clear without options and check for
a setting request, using actual refusal to warn.

Bucket other, confidence confirmed from source for skipped request and unsupported warning. Actual change of effort
depends on the new default.

possible_cover none, proposed_drop false.
