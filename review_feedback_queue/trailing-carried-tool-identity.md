# An approval can show another active call’s details when distinct tool IDs map to the same key

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

If distinct tool IDs collapse to the same displayed ID, an approval can show the wrong command. Ordinary vendor use is
unconfirmed.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s30`, log line 96, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1490-1493,1564-1572,1865,1906-1918,2034-2050`

TLDR After a mid-turn send, Farhelm can show a different command’s details while asking for approval, and can mark the
wrong command finished.

Details: supervisor direct_agent/transcript.rs:80-94 passes through valid IDs and substitutes stable digests for others
in the same namespace. This lets different agent IDs share a stream key without a hash collision. Before this patch
acp.rs:1483-1498 in the parent drained open tools before sending a queued prompt. The new cross-turn path keeps both
calls active in the same conversation.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:524-533,2216-2232,2037-2044 accepts agent-supplied tool IDs.
:1580-1583,1654-1662,2108-2148 emits separate starts, tracks the common key once and removes it on either completion.
GUI direct_agent/transcript.rs:412-449,539-545 updates the newest match, so an earlier row may stay running even on
cancellation. An approval referencing the first call by ID without supplying its own body (accepted shape in
acp/tests.rs:970-979) gets the shared key at acp.rs:1955-1979,1996-2008. GUI transcript.rs:665-671,1147-1162 and
view.rs:2829-2834 render the second call’s content. view.rs:1612-1624 sends the user’s choice to acp.rs:2320-2345 for
the first RPC.

R-N40W8 CONTRACT/direct-agents.md:147-150 requires “the exact command, path or diff the agent asks about”.

R-S4ME6 supervisor direct_agent/CONTRACT.md:670-671 expects a carried command’s end under the next turn. Use disjoint
identity namespaces or bind active calls to unique internal keys, refusing ambiguous approvals.

Check that separate calls keep their own details, updates and cancellation across supersession.

Bucket highest for incorrect consent, confirmed conditional source path from external agent data through the shipped
approval control. Very unusual ID overlap, no evidence ordinary Antigravity versions generate it, no unauthorized
execution demonstrated. The mapper and same-turn weakness predate this change.

possible_cover s27 concerns one call with a revised body. Here the request has no body, so merely preferring
request-supplied content will not fix this. s6 needs count eviction, restore/r19 and ready/r18 need recovery.

R-W4Y0S and R-Q76YA GUI direct_agent/INTERNALS.md:159-162,182-185 allow fold sharing for reused IDs only.

R-GB1W8 supervisor direct_agent/CONTRACT.md:460-462 does not filter tool references. proposed_drop false. Supersedes the
initial display-only assessment.
