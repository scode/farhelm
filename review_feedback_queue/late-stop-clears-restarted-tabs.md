# A delayed Stop can mark a restarted session exited and clear its new tabs

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When another caller restarts a session, an earlier Stop can make the new run look finished and hide tabs until another
host refresh.

## Details

### Source from `transport/l8`

Change under review: 2688572d19c079424d9f015ffd1a82328eacd53c

Location: `crates/farhelm-helm/src/sessions.rs:3322`

crates/farhelm-supervisor/src/service/handlers.rs:1271-1279 holds the lifecycle claim through sending the Stop reply,
but not through the helm processing it. Independent work in
crates/farhelm-helm/src/sessions.rs:3364-3393,3663-3699,4133-4138 can resume in either order. manager/activity.rs:88
counts overlaps rather than excluding them. A later Restart can complete and its requested listing
(manager.rs:3066-3089) can already have shown a live run while the Stop waiter is delayed.
manager.rs:2882-2900,2918-2934 checks host identity and connection only. sessions.rs:3322-3337 then changes that newer
live row to Exited and clears tabs without rechecking the run. The supervisor's hint can already have been answered
(manager.rs:6974-6978). No additional immediate refresh follows a definite exit. Use a per-session ordering guard or
detect intervening records and refresh instead of editing on ambiguous evidence. Distinct from l3 because the operation
affected is Stop and it requires a later lifecycle action. No additional destructive effect established.

Suggested bucket: other, temporary false status under overlapping requests. Confidence: confirmed from independent tasks
and cache writes, not observed during execution.

Possible cover: none

Proposed drop: none
