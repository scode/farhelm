# Failed cleanup after an unanswered environment launch still tells the user nothing launched

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A sandbox or container may still be running the requested session when Farhelm says “Not launched.” Retrying can start a
second copy.

## Details

Independent check. Main environment/mod.rs:497-527 confirms the uncertainty and retry warning for both providers when
create_unanswered is true. The cited source does not establish that the caller supplies that flag correctly or sets
outcome_unknown on the published run. The reviewed tensorlake_add.rs:1424-1445 makes those separate obligations. Full
coverage remains unverified.

### Source from `launch-confirm/l1`

Change under review: e528bd0bb9c0808b45187c74fc98440e021f0643

Location: `crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs:687-695`

The change codifies an existing problem in the new test at
crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs:670-695. It requires the same definite prefix even
when removal fails. Trace a lost response after the supervisor starts the session through
crates/farhelm-helm/src/sessions.rs:2208,2286-2292 and src/provisioning/tensorlake_add.rs:1412-1445 in that crate. Even
if the provider cannot remove the machine, src/environment/mod.rs:473 asserts failure and the run never sets
outcome_unknown. A broken connection to the container host can prevent both confirmation and cleanup.
CONTRACT/session-creation.md:197-203,785-801 excludes unknown outcomes. Distinguish an unanswered create followed by
unconfirmed removal, set the unknown marker, retain cleanup instructions and warn to check Hosts. Change the test to
distinguish those cases. Source only. Synthesis: the test exercises a wrong SessionDeleted reply and failed container
removal, not an actual surviving process. Fixture::finish at session_launch_failure_tests.rs:297-312 observes the task
result only. A regression in the pushed run's unknown flag alone would pass. Assert the run message and flag as well.
tensorlake_add.rs:355,711-713,1412-1445 distinguishes panic from ordinary cleanup. R-DS5H8 explicitly prescribes the
prefix for sandbox failures, so this is a recovery wording defect requiring that rule to change too, not a claim that
the implementation violates that narrower instruction. Whether a particular session survived is unknowable from these
failures.

Suggested bucket: other, misleading recovery advice in a narrow case. Confidence: confirmed for the wording and
inability to establish absence.

Possible cover: CONTRACT/environments-sandbox-sessions.md:450-462 R-DS5H8 explicitly prescribes “Not launched.” and
R-F4YP1 covers cleanup ending a started agent. Neither explains accepting that assertion after unsuccessful cleanup.
Reconcile with R-Q8HQG and R-0NTQR.

Proposed drop: none
