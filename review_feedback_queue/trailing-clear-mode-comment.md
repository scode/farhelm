# The restart comment still rules out learning the permission modes again after /clear

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

A code comment overlooks that clearing a conversation can restore permission information lost on restart.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l42`, log line 136, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1273-1276,2354-2357`

TLDR: The code now lets a running session recover its permission indicator after /clear, but the explanation of recovery
still tells maintainers this is impossible.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:607 drops invalid saved metadata. The pre-existing statement
at :2354-2357 that “only a session/new, load or resume reply lists them, so that run cannot latch again” no longer holds
for an already open session because :1176-1179,1273-1276 adds session/new to that same run and reinstates the advertised
modes. A later actual switch at :1890,1124-1131 can set the latch again.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 see acp.rs:670-675,1300-1302,1401-1404,2064-2072,1203-1211 and the stale
statement at :2542-2546.

R-3CZP5 supervisor direct_agent/CONTRACT.md:478-480 says a dropped list leaves none “until the agent’s next session/new,
load or resume reply lists them”. Remove the permanent limitation and mention the next fresh conversation as a source of
modes.

Check restoration with discarded metadata, a successful clear advertising modes, then a change to a listed unrestricted
mode.

Bucket other.

Confidence confirmed by source for the code comment directly invalidated by this change. No runtime failure or claim
about actual vendor replies. Separate from f3, which concerns the contract summary for identifying a switch.

possible_cover none. proposed_drop false. Basis quoted source and rule.
