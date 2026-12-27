# Update can proceed after the connection reports another owner during the installed-version check

Reviewed commit: 33df30317d3a2a8049fdba28b86fecfd8eb453c5

## TLDR

A stopped supervisor that restarts under another helm during the version check can have its software replaced and
service restarted despite Farhelm already showing that it belongs to someone else.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/l17` at `crates/farhelm-helm/src/provisioning/service.rs:3538–3546,3672–3691`.

Commit `33df30317d3a2a8049fdba28b86fecfd8eb453c5` adds the version-query interval to an existing race.

Source only. The last manager check precedes the independent probe. After an absent response, service.rs:3857–3875
awaits up to two version commands (backend.rs:3326–3347). Meanwhile the separate sessions actor can receive and publish
an ownership refusal at manager.rs:6383,5243–5264. An older installed program passes the version check.
service.rs:3672–3691 then registers with no discovered identity, requests a retry at 1673–1712 and proceeds to Execute
without checking the refusal. Verify by tracing that state change during the version read. Recheck the manager decision
after the read before registration can nudge the actor, and retain any intervening refusal through admission.

Suggested bucket: high, unwanted replacement and restart of a managed service, no session loss established.

Confidence: confirmed by source, timing dependent.

Possible cover: R-QPEP8 and R-V0PFN allow proceeding when the other owner is unknown. Here it is published before
installation.

Proposed drop: none.
