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

## Review through 4ef2ac63

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

If a host changes while Farhelm downloads an automatic update, it can replace the software on a different installation
and leave its managing Farhelm unable to connect.

### Source from `host-connection/l1`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/provisioning/service.rs:3814`

Confirmed by source at range end. In crates/farhelm-helm/src/provisioning/service.rs:2407 admission checks the
connection once. Between then and :3498 a download can span a switch of the running installation at unchanged connection
settings. A previously managed host can now answer with a different identity on the same older protocol and build. Even
if manager.rs:5343 has already published identity_unexpected, service.rs:3954 checks only registration and :4184 permits
all VersionSkew. backend.rs:3049,3150 discards even the new hello's identity and other-owner report.
service.rs:3814-3850 checks versions/schema, then :3501 executes. Same failure for takeover alone when the older
supervisor supports owner reporting (requires a subsequent protocol increase). Trace the automatic path with unchanged
dial settings and a changed reported identity, which older supervisors can already send. Retain negative evidence for
automatic revalidation, check the current actor again, and preserve manual Update. Amend R-36WYV accordingly.

Synthesis: registration itself does not supply a final guard. service.rs:3846 sets identity to None, :3881-3890
registers then returns Execute, :1717-1748 passes no identity to the store, and :1752-1772 only requests a new dial. At
unchanged paths store.rs:9214-9217 preserves managed_by. An eventual refusal at attach is too late to stop installation.
This differs from ssh/l3 about Setup accepting stale evidence at attach. In provisioning.rs:4957-4992,5141-5207 the
manual update test constructs observations with no place for this negative evidence, and automatic_sign_in.rs:639-698
tests a change before admission only. Neither exercises the post-admission gap.

Suggested bucket: high, a different installation can be updated without user action and lose access from its managing
helm. No established loss of processes or data. Confidence: confirmed by source for changed identity. Owner-only timing
requires an older protocol with owner reporting.

possible_cover: crates/farhelm-helm/src/provisioning/CONTRACT.md:716 R-36WYV says discovery omits this information, but
does not accept ignoring a changed installation during automatic updates. CONTRACT/hosts-provisioning.md:370-374 R-39HEM
requires skipping it. Neither legacy migration nor a failed uninstall is involved.

proposed_drop: none.
