# A late rename reply can suppress the required lost-status Delete question

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

With Skip enabled, a late rename reply can let Delete stop a running agent without the required question after Farhelm
loses its status. This also affects a batch deletion.

## Details

### Source from `bulk-actions/l12`

Change under review: ea14b601de45f55ed025d66b2ae4b59162560129 (incomplete fix relying on pre-existing cache behavior)

Location: `crates/gui/farhelm-gui/src/session_list/delete.rs:323-338`

For a tabless direct session reconnecting with provisional Unknown
(crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:724-740), service/handlers.rs:507-527,565-579,2676-2680 allows a
rename snapshot before permanent refusal and a concurrently sampled list after it. If the list commits first,
service/status.rs:765-766 has supplied authoritative Unknown. crates/farhelm-helm/src/sessions.rs:3943-3955 then records
the delayed reply. manager.rs:2851-2859 checks connection identity, not ordering inside it. store.rs:11189-11208 and
session_cache.rs:175-199 keep the Unknown status but overwrite its authoritative flag with false. Until the next
refresh, GUI session_list/delete.rs:304-338 and bulk.rs:1178-1194 skip the question required by
CONTRACT/session-status-row.md:491-496 and R-CR7XB. Check this ordering with both cache writers. Preserve the newer
status evidence for a same-run rename while allowing a new supervisor to start provisional.

Ordering cross-check: sessions.rs:5996-6020 and supervisor service/core.rs:3954-3962 check retired launches, not whether
direct status is provisional. service/status.rs:663-679 takes a snapshot before service/core.rs:13291-13296 awaits
checkout metadata. The refresh and rename acquire the cache lock independently at manager.rs:7398 and :2857, after
sampling. An intervening list commit therefore need not change the rename's connection claim.

Impact verified: crates/farhelm-supervisor/src/direct_agent/runtime.rs:2730-2734 distinguishes NewerCheckpoint and
Unusable from foreign or unreadable tags. service/core/tests/direct_agents.rs:9377-9445 specifies those two permanent
refusals with an agent still running and checks that the displayed Unknown's Delete ends the host.
crates/farhelm-proto/src/lib.rs:3633-3641,6769 chooses NoTabs for tabless Unknown with either flag. Thus a Delete in the
stale-reply interval can end that running agent without the required question, including as part of a batch. Keep the
flag when merging an older same-connection rename over a newer authoritative Unknown, with a separate restart test.

Suggested bucket: highest, user-owned process can be lost outside the required confirmation. Confidence: confirmed by
source for the stated ordering, no runtime observation.

Possible cover: R-PR742 retains the prior status and replaces other fields, but this is an older mutation in the same
connection, not a fresh supervisor starting up.

Proposed drop: none
