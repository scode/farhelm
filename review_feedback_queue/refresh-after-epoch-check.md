# An older in-memory list can undo a successful Stop or tab change after the epoch check

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

On a host without an installation identity, a stopped session can reappear as running or a closed tab come back until
another refresh.

## Details

Independent check. manager.rs:7358-7392 and 7646-7679 support the narrow race and temporary display regression. However,
lines 6974-6980 and 7007-7035 also consume the retained observations for hint accounting, alerts and blocked marks. The
cited FILTER.md:24-42 requires the entire consequence to qualify. The display-only premise is insufficiently
established.

### Source from `transport/l6`

Change under review: 2688572d19c079424d9f015ffd1a82328eacd53c (new edits rely on an existing publication gap)

Location: `crates/farhelm-helm/src/manager.rs:7358`

manager.rs:7358-7392 checks the epoch under cache_lock but releases it on returning LiveSessions::Set. Another worker
can now complete edit_session (:2882-2903,2979-3062), including changing the published row and incrementing seed_epoch.
serve at :6973-7001 accepts the older result as kept. publish_refresh :7646-7679 checks only hold and connection and
replaces the entire list. This violates sessions/INTERNALS.md R-CP674 and sessions/CONTRACT.md R-86HKJ. The test
sessions_tests.rs:12660-12730 edits while the list is held before comparison. Inspect the separate gate at
manager.rs:6983 for the missed interval. Hold the guard through actual publication or revalidate epoch atomically there
and treat discarded evidence consistently.

Suggested bucket: other, rare temporary incorrect display. Confidence: confirmed by source for concurrent workers.

Possible cover: none

Proposed drop: none
