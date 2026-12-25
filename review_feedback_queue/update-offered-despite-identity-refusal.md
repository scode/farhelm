# Update is offered on hosts whose identity makes Farhelm always refuse it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A reinstalled server reads "Identity mismatch". The user opens its menu, sees Retry, Adopt and "Update: Install the
newer Farhelm version", guesses that an update will sort it out, and gets a refusal. For a host that has stopped
reporting its identity, Farhelm's own advice is to "fix or update Farhelm on this host", and Update refuses that as
well.

## Details

`offers` withholds Update for hosts that are suspended, stopped, changing, leaving, too new or owned by another Farhelm
(`crates/gui/farhelm-gui/src/hosts/offers.rs:571-578`, 599-604), but not for `IdentityMismatch`, `Duplicate` or
`IdentityUnverified`. The helm refuses the first two before it looks at the host (`require_update_trusted`,
`crates/farhelm-helm/src/provisioning/service.rs:3705-3722`). For the third, planning refuses an answer without an
identity when one is on record, and the advice to update is at
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:720-723`.

Fix: grey Update in these states with a reason such as "Resolve this host's identity first", and drop "or update" from
that advice, or say that the update has to be made on the host itself.

Bucket: `other`. The states are uncommon, and the refusal does appear in a dialog.

Confidence: confirmed from source. The unverified case needs an unusual host, since current versions always report their
identity. The cited code is unchanged on main at `f3cacd97a`.

Possible cover: R-NEN0F and R-DRFP1 cover the decision about the identity, not the offer.
`identity-refusal-shown-as-host-error.md` is about the refusal's wording.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.

For a host with an unverified identity, both planning and the confirmation refuse with `update_identity_unverified`
(`crates/farhelm-helm/src/provisioning/service.rs:544-549`). The test
`update_refuses_missing_identity_at_planning_and_confirmation` pins that. R-DRFP1 gives the ways out as fixing the host,
giving it another destination or removing it, and does not mention Update. `plans/queue/host-settings-keep-edits.md`
rewords this advice for sandboxes and containers and keeps "Fix or update Farhelm on this host".

For a mismatched or duplicate host, PR 3 of `plans/queue/host-updates-land-safely.md` words the refusal so that it says
what to do. Greying Update there is then the smaller part of this item.
