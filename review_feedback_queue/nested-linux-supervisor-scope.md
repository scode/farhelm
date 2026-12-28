# Stopping a Linux session can still terminate a supervisor started inside it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If someone opens Farhelm inside a Linux session, stopping that session can also stop the supervisor managing their other
sessions.

## Details

The rules explain why this happens. It is unclear whether they accept losing a supervisor this way. The higher priority
reflects process loss if they do not.

### Source from `desktop/f4`

Change under review: 9807e49a8ed1de196e8527f690cc85e99aeb19c1

Location: `crates/farhelm-supervisor/src/service/sweep.rs:561`

Revising the prior drop after independent disagreement. At the pinned range end,
crates/farhelm-desktop/src/lib.rs:1478-1480 removes inherited session markers and
crates/farhelm-supervisor/src/service/sweep.rs:554-565 excludes the supervisor from the process walk. Neither changes
systemd scope membership. Stopping the enclosing scope still ends both app and supervisor. This is a remaining
limitation of the reviewed fix, with no evidence the change introduced the scope behavior or that programs in other
sessions are lost. Verify by comparing the two cleanup paths with CONTRACT/process-cleanup.md:140-143. If the supervisor
must survive, start it outside the originating session scope. Otherwise document why the loss is acceptable.

Suggested bucket: highest, termination of a running supervisor process. Loss of other sessions is not established.

Confidence: confirmed by source and contract for the shared-scope case. No runtime observation.

Possible cover: The prior drop relied on R-FF6BP in crates/farhelm-helm/src/provisioning/CONTRACT.md:910-918 and R-SRER9
in crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:465-472. The independent check cites the corresponding
passages at :1021-1032 and :586-595. They describe shared scope termination and explain the self-exclusion from sweeps.
They do not explain why supervisor loss is accepted. R-TC54G limits the exception to unscoped cleanup. The summary
labels alone do not settle acceptance.

Proposed drop: none

Coverage check against crates/farhelm-helm/src/provisioning/CONTRACT.md R-FF6BP,
crates/farhelm-supervisor/src/service/sweep/CONTRACT.md R-SRER9. The rules explain shared scope membership and limit
exemption to unscoped teardown. They do not expressly accept the resulting process loss.
