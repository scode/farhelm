# A model the new conversation offers can be reported unavailable after /clear

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Clearing can miss a model beyond the first 64 choices or mistake a secondary setting for the main one.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A model the new conversation offers can be reported unavailable after /clear

Reviewer `clear/l25`, log line 80, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1014-1028,1259-1279,2626,2668-2685`

TLDR: A previously selected model or effort can be lost even when the new conversation still offers it, if the choice
moves beyond the first 64 entries.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/acp.rs:1387-1396 takes the old
current ID. :1405-1408,2774-2807,2814-2817 reduces the new list to 64 choices (transcript.rs:51-55). If the agent has a
different default and the old ID is still offered beyond that prefix, :2857-2874 and :1093-1107 take the NotOffered path
and warn incorrectly. This also applies to an effort list refreshed by a model change (:1847-1850). Unlike l19 both
current values can be fully reported.

R-A6JEC direct_agent/CONTRACT.md:425-430 requires carry based on the reported configuration. R-BWGME:532-533 permits
fallback for a value the new conversation does not offer. Retain exact carry matches during bounded projection or
resolve them against the agent’s full reply before truncating.

Check a reordered short-ID list still within crates/farhelm-proto/src/direct_agent.rs:72 (512).

Bucket other.

Confidence confirmed for source behavior. No evidence this agent normally advertises such a list.

possible_cover R-ZE9PQ:605-608 allows shedding choices to fit viewer snapshots, not a fixed cut in deciding what the
agent offers for carry. proposed_drop false.

### A secondary model or effort can suppress restoring the user's main choice

Reviewer `clear/l26`, log line 81, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/acp.rs:1259-1267,2668-2685`

TLDR: When two settings share a category, /clear can silently keep a different main model or effort because a secondary
setting already has the requested value.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/gui/farhelm-gui/src/direct_agent/slash.rs:232-238,496-506 sets the
first option of the category, view.rs:3152-3164 shows that option, and
crates/farhelm-supervisor/src/direct_agent/acp.rs:1387-1396 carries that option’s current value. But :2863-2874 skips
the switch if ANY option of the category has it. With the same primary option still offering the old value but at
another default and the secondary already on that value, :1093-1095 skips it without warning. The wire accepts repeated
categories (crates/farhelm-proto/src/direct_agent.rs:637-648).

R-A6JEC supervisor direct_agent/CONTRACT.md:425-430 and CONTRACT/direct-agents.md R-QHC43:249-251 require preserving the
user's choice where offered. Use a consistent target for selecting and testing the current value, including after
model-driven changes. Distinct from slash l5, no menu metadata race required.

Bucket other.

Confidence confirmed for source behavior with repeated categories, likely user impact only if those represent distinct
settings, not known for a specific vendor.

possible_cover none. proposed_drop false.
