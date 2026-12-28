# A failed owner write lets the next dial forget another Farhelm even without a restart

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A temporary database write failure can undo the warning that another Farhelm manages the host and make it eligible for
automatic updates again.

## Details

### Source from `host-connection/f6`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/manager.rs:4933`

crates/farhelm-helm/src/manager.rs:4926-4945 logs a failed store write and updates only the pass-local row. Suppose
ThisFarhelm was stored, another helm takes over and the actor sees its refusal (:5384-5393) while the database cannot
commit. The next retry replaces the row from storage (:5062-5068,7495-7504). A skewed hello without a report
(:5316-5345) reuses the old ThisFarhelm even though this process has already learned otherwise. This can occur on a
switch to an older supervisor that cannot report ownership. The stored refusal can also be lost across a helm upgrade to
a newer protocol. provisioning/automatic.rs:183-195 then permits a lower protocol and matching identity. The comment
saying the next pass retries does not hold for a silent owner field. Keep a pending negative observation scoped to this
entry and installation until persisted, superseded by a connection, or invalidated by a settings change. Retry the write
independently of a repeat owner report. Explicitly settle the restart behavior when persistence fails.

Suggested bucket: high, rare automatic update of another manager's host can lock it out. Confidence: confirmed by source
for stale state and eligibility, conditional on a failed write and a subsequent skew without an owner report.

Possible cover: CONTRACT/hosts-connection.md:611-612 R-QPEP8 and CONTRACT/hosts-provisioning.md:370-374 R-39HEM. The
code comment acknowledges the tradeoff. Neither rule accepts it. R-F3K7T at
crates/farhelm-helm/src/store/CONTRACT.md:210-211 allows NORMAL sync, which is separate from discarding a known write
error in a running helm.

Proposed drop: none.
