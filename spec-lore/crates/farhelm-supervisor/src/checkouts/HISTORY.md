# History: crates/farhelm-supervisor/src/checkouts

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol and schema changes

- undated (R-79WVS): supervisor schema 18 added the checkout registry, memberships, origin provenance and preparation
  snapshot to the store, alongside session and intent state; source: I0379.1
- undated (R-QRM58, R-79819, R-66QX4): protocol 55 added the `membership_only` mode of `BrowseDirectory` and the
  required `managed_checkout` reply boolean; source: I0392.4

## Ready checkouts

- 2026-12-24 (R-N5ZT0): the maintainer approved that the final fast-forward of a ready checkout doesn't apply a user's
  `merge.verifySignatures` setting, because it completes a clone and an ordinary clone doesn't apply it either. Until
  then the setting failed the launch when the newer commit was unsigned; source: the maintainer's planning answers of
  2026-12-24 for the `checkout-spares-never-block` plan (triage outcome
  `spare-checkout-signature-setting-fails-launch.md`).
