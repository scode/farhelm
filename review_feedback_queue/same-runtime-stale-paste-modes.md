# A new viewer can paste with stale modes while the same runtime reconnects to its terminal host

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A session opened while the supervisor is reconnecting to its local terminal host can still show the old screen and
submit a multiline paste as separate lines.

## Details

### Source from `reconnect/l5`

Change under review: 15a3d92d84d3cd98ceae238ab1eb22b2c245290d (incomplete coverage of an existing problem, not
introduced by the wait)

Location: `crates/farhelm-supervisor/src/service/grid_stream.rs:532-540`

Confirmed the distinct reconnect path. In crates/farhelm-supervisor/src/hosts/terminal.rs:711-717,4191-4207 caught_up
only covers the original adoption. At 4276-4344,4354-4370 a live runtime reconnects without withdrawing it or advancing
adopted_end to the new Info. For a previously caught-up terminal at the same size,
crates/farhelm-supervisor/src/service/grid_stream.rs:450-452,532-550 skips both waits even with unread journal output.
Input at 1122-1140 uses the stale published modes, and the runtime accepts input independently of journal progress
(hosts/terminal.rs:3243,3286-3302). A change to bracketed paste during the interruption can thus be missed even on a
short recovery. Verify by tracing the existing dropped-connection test in hosts/terminal/tests.rs and contrasting the
new adoption-only fixture. Mark readiness false on disconnect and wait for the resumed journal position before releasing
a new viewer.

Suggested bucket: high for unintended submission, highest only if a route to loss of work is established. Confidence:
confirmed by source for the readiness gap, timing dependent.

Possible cover: R-GC6C3 distinguishes resumption from R-WQRM7 re-adoption. R-M37BD explicitly discusses adoption and
timeout only. This is an uncovered functional case, not a claim the timeout violates the rule.

Proposed drop: none
