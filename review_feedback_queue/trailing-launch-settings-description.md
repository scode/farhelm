# Launch details promise applied settings but show requested ones

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Launch details show requested model and effort even if the agent fell back to different settings.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l27`, log line 73, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `CONTRACT/session-status-row.md:329-333`

TLDR: A launch can warn that a chosen model is unavailable and start with the agent's own model. The session row and
command help can still say Farhelm set the unavailable model.

Details: R-SEM24 and R-X68AF at CONTRACT/session-status-row.md:27-29,52-54,234-236,329-333 now specify what Farhelm
“applied at launch”. spec-lore/HISTORY.md:638-645,664-668 distinguishes launch choices from later changes.

At tip crates/gui/farhelm-gui/src/permission.rs:49-61 reads stored launch selectors only.
session_list/row_marks.rs:221-235 and session_pane/details.rs:306-308,506-515 present those as set. A normal explicit
model selection (R-GXK7M CONTRACT/harness-antigravity.md:57-58,189-197) need not be offered at startup.
crates/farhelm-supervisor/src/direct_agent/acp.rs:921-943 skips the change and warns instead, allowed by R-ZE9PQ
direct_agent/CONTRACT.md:590-592. The launch remains the requested one (e.g.
service/core/direct_agents.rs:1704,2040-2045). The changed rule and tests describe the existing UI too strongly even
before any slash command. Distinct from l14, survival across clear or restart. Label these as launch requests in both
rules and UI, or record and display verified launch results separately.

Check a selectable model missing in the initial response. No claim about frequency or permission enforcement.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: The UI implementation predates this patch. The newly edited spec's applied-at-launch claim is the
target.

R-ZE9PQ describes fallback, not an exception authorizing the hovers to describe it as applied. proposed_drop: false.
Basis: cited source and contract above.
