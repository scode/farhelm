# A carried choice reported unavailable in the setting reply can be lost without warning

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

After a clear, a switched model or effort can go unannounced even when the agent reports the change. An ordinary setting
change can fail silently too.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A carried choice reported unavailable in the setting reply can be lost without warning

Reviewer `clear/l30`, log line 119, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1014-1028,1277-1303,1659-1700`

TLDR: A user’s prompt can run with a different model or effort after /clear without the promised warning, even though
the agent returned enough information to warn.

Details: At f677bd92fbe8e8a2e05117c293808c31e9ce5f61
crates/farhelm-supervisor/src/direct_agent/acp.rs:1405-1408,1424-1434 carries an old ID as unknown when session/new
supplies no options. At :1059-1073,1093-1108 the driver consumes that step before sending its setting request and only
warns for a value known unavailable then. If the first authoritative options arrive in the non-error reply to that
request, name another current value and no longer offer the requested ID, :1844-1879 accepts the list without checking
the request, emits metadata, and advances. :1186-1191 refreshes only remaining steps. No warning before held prompts go.
This is distinct from l4’s stale display on explicit rejection. Here the display can be accurate.

R-A6JEC supervisor direct_agent/CONTRACT.md:425-430 requires sending unknown values and R-BWGME:532-533 says “a model or
effort the new conversation does not offer is a warning”.

Check the returned options for the in-flight carried ID and warn when they establish fallback, keeping the actual
reported value.

Check a clear with no opening list and a complete setting reply excluding that ID. acp/tests.rs:2773-2789 uses empty
setting replies instead.

Bucket other, confidence confirmed source for conditional missing warning. Requires a non-error reply reporting fallback
rather than an RPC error. No evidence of its frequency or occurrence with a particular agent. No claim of a missing
warning when the requested value is still offered and current.

possible_cover none. proposed_drop false. Basis source only. Incoming slash l44 shares the unchecked setting-response
path at tip acp.rs:1844-1879. The user-initiated menu setting arrives via
crates/gui/farhelm-gui/src/direct_agent/view.rs:1989-1994,2049 and acp.rs:2351-2365 with startup false. Clear carries
with startup true (:1093-1097) and advances directly to release. Consider a common response check, preserving the
distinct R-BWGME:532-533 automatic fallback warning case. No additional finding for the manual setting.

### A slash setting change can finish on a different value without explaining the mismatch

Reviewer `slash/l44`, log line 105, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1733-1739`

TLDR: The model or effort menu can close and the draft disappear even when the agent reports that the old value is still
active. The status line can show the old value, but the user gets no explanation of the failed change.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/slash.rs:445-448 selects the pair and
crates/gui/farhelm-gui/src/direct_agent/view.rs:1733-1739 dispatches and clears the editor. The supervisor's shared
response handler (crates/farhelm-supervisor/src/direct_agent/acp.rs:1659-1697 at review, :1837-1878 at tip) retains both
requested IDs but accepts all returned configOptions without comparing. For a single outstanding change via the new
desktop control, a successful RPC with the same option explicitly still at its prior value and the selected choice
absent simply republishes the returned metadata.

At tip :2351-2365 checks the choice only before dispatch, :1140-1156 sets startup false for this ordinary input, and
:1867-1875 warns only on RPC error. Desktop direct_agent/view.rs:1990-1992,2042-2054 clears its note and keeps no
expected setting. direct_agent/transcript.rs:497 and view.rs:3083-3091,3152-3165 show the reported current value without
a diagnostic.

R-QHC43 CONTRACT/direct-agents.md:249-251 defines the intended change, and R-0GZCQ CONTRACT/global.md:51-52,223-233
requires an actionable error for failure.

Check the requested pair against explicit contradictory metadata and surface a warning that the change was not
confirmed, accounting for superseding choices. Limit this to an unambiguous mismatch with no later change. No inference
about a particular vendor, a reply omitting metadata, or the agent's actual internal configuration. The desktop path is
new, the underlying reply handler already existed.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: clear/l30 shares the reply handler. This is an ordinary user choice, no new conversation or carry. Can
be fixed together.

R-BWGME crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:528-534 addresses clear specifically.. proposed_drop:
false. Basis: cited source and contract above.
