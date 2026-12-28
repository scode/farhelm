# Cancelling recipe deletion can put a stale prepared snapshot back after its source is gone

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A prepared snapshot that should await cleanup can remain listed as the recipe's current preparation and keep billing.

## Details

### Source from `sandbox-keys/l4`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1875`

Paths relative to crates/farhelm-helm/src/tensorlake/. Rebuild at build.rs:904-936 replaces and deletes the old built
snapshot but retains the old preparation (prepared.rs:99-118 tracks source separately). Under a different project's key
both current IDs are unconfirmed. At build.rs:1867-81 put_back tests only whether the replacement built ID survived, so
restores the old preparation too, contrary to INTERNALS.md R-2665F. It stays stale, so the launch freshness check still
prevents reuse. Check actual source_snapshot before restoring or clarify the rule if only absence of any built layer
matters. build_key_tests.rs:505-530 uses matching lineage.

Suggested bucket: other because readiness checks still prevent use

Confidence: confirmed by source

Possible cover: none

Proposed drop: none

Coverage check against bcdbb36d crates/farhelm-helm/src/tensorlake/build.rs:1982-2001 (put_back), 884-918 (rebuild),
1742-1815 (consent before deletion), crates/farhelm-helm/src/tensorlake/INTERNALS.md:874-882 (R-2665F). Main fixes
restoration after deletion fails. The prepared snapshot can return only if its source ID matches. A rebuild can still
replace the source without clearing the old preparation. If another project’s key leaves both IDs unconfirmed, deletion
returns for consent before delete_current or put_back. That can leave the stale preparation listed and billable.
Freshness checks still prevent reuse.
