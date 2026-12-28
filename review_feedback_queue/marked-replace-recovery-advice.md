# Marked Replace can hide the recovery instructions for an unread agent host

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A session shown as stopped can repeatedly refuse Replace with no actionable explanation when the agent socket folder
needs repair.

## Details

### Source from `activity/l8`

Change under review: 15c81f93ca7ba42994a731e0c2a9a050232132a2

Location: `crates/farhelm-helm/src/sessions.rs:5462-5468`

Confirmed the route by source. Consider a direct session stopped during startup before capturing a conversation
(crates/farhelm-supervisor/src/service/status.rs:2284-2293, agent_kind/mod.rs:2491-2498). After supervisor restart with
the socket directory refused, service/status.rs:364-375,677-680 now yields provisional Unknown without a missing
terminal. crates/farhelm-helm/src/session_cache.rs:147-152 keeps the displayed exit, so
crates/gui/farhelm-gui/src/session_list/bulk.rs:745-757,887-889,674-675 offers and sends Replace for an ordinary
copyable launch. But crates/farhelm-helm/src/sessions.rs:5441-5468 reads the raw listing via manager.rs:899-943.
crates/farhelm-proto/src/lib.rs:1568-1570,1580-1585 now returns only “Farhelm can't confirm this session has ended or
lost its terminal.” This bypasses the supervisor's precise explanation at service/core.rs:15123-15132 and
core/direct_agents.rs:1313-1328. Before the change the recorded exit passed the helm check. The test in
service/core/tests/direct_agents.rs:2714-2782 calls the supervisor precheck directly. Verify at the helm boundary and
retain the refusal while conveying the recovery step, for example by surfacing the supervisor's precheck reason.
Additional premise checks: the stop is after host creation, before protocol opening and before any failure, on the same
boot with no tabs. direct_agent/CONTRACT.md:748-750 specifies Exited. service/sweep.rs:2352-2392 records StopCompleted
and store.rs:608-623,6082-6091 preserves the address. GUI session_list/restart.rs:60-64, replace.rs:291-297,429-445 and
farhelm-proto/src/lib.rs:3633-3640 establish that a current non-retired agent launch without Resume gets the marked
Replace request. No assumption about consent bypass or a replacement being created.

Suggested bucket: other, persistent but uncommon diagnostic regression. Confidence: confirmed from source only.

Possible cover: R-0GZCQ CONTRACT/global.md:51-52 requires actionable errors. R-M429Y mandates refusing an unverifiable
source and does not waive the explanation.

Proposed drop: none
