# Automatic update summary omits the legacy migration exception for hosts without a confirmed connection

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the short rule would stop some existing hosts from receiving automatic updates after upgrading Farhelm,
despite the explicit decision to keep updating them.

## Details

### Source from `host-connection/f4`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `CONTRACT/hosts-provisioning.md:82`

CONTRACT/hosts-provisioning.md:82-85 R-39HEM excludes hosts on another protocol version without a previous connection at
current settings. The exception at :378-381 counts signs of earlier contact instead. For example, a pre-116 registry
with identity and delivery stamps can have had its destination changed without a successful connection there.
crates/farhelm-helm/src/store.rs:449-452,9667-9689 and store/CONTRACT.md:213-216 show why it still qualifies on
migration. Even without a settings change, a schema-107 SSH identity alone counts, as store.rs:21743-21808 tests.
Synthesis also found the same omission in the new R-F3K7T summary at crates/farhelm-helm/src/store/CONTRACT.md:76-78. An
implementation leaving the new column NULL on every old row would satisfy that summary and violate :213-216. Include the
legacy-entry exception in both summaries and point to the migration criteria. This concerns the spec summary, not the
intentional migration behavior.

Suggested bucket: other, spec maintenance. Confidence: confirmed by source.

Possible cover: spec-lore/HISTORY.md:1750-1757 confirms the choice. Proposed drop: none.
