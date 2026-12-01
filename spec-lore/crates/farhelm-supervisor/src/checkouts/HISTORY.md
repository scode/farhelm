# History: crates/farhelm-supervisor/src/checkouts

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol and schema changes

- undated (R-79WVS): supervisor schema 18 added the checkout registry, memberships, origin provenance and preparation
  snapshot to the store, alongside session and intent state; source: I0379.1
- undated (R-QRM58, R-79819, R-66QX4): protocol 55 added the `membership_only` mode of `BrowseDirectory` and the
  required `managed_checkout` reply boolean; source: I0392.4
