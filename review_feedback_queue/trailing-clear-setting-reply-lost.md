# A lost setting reply can prevent /clear from opening a new conversation for the rest of the run

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Losing a setting reply can disable clearing until the session restarts.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l10`, log line 65, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1165-1166,2198-2249`

TLDR: A lost setting reply can disable /clear for the rest of the run. Viewer changes at 2159-2186 leave pending RPCs
removed on the matching response at 1530-1536. If a gap consumed the response, Ready gap handling only resolves
permissions and marks the turn uncertain. Even when idle, every subsequent clear now sees the orphan request and refuses
indefinitely. Persists in saved driver requests.

At tip acp.rs:2423-2437 still leaves requests.

R-BWGME requires refusal while outstanding but does not accept permanent blockage after output loss. Retire uncertain
setting requests at a gap with a warning and ignore late replies by ID, or provide explicit recovery. Rare, session
restart workaround.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:1239-1242,1708-1714,2423-2437 still require a matching response.
After 21123d0a545e5c3502fb3924dd0631ef3d02af7c :1254-1298 can still discard a nonempty queue while refusing to open a
new conversation. “Disable” applies only to opening.

R-BWGME CONTRACT.md:518-521 does require refusing while unanswered, so the finding concerns missing recovery for a lost
response, not a request to bypass that safety check.
