# Successful preparation leaves the source snapshot’s legacy key unknown

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After an upgrade Farhelm can use an old snapshot successfully and still ask the user to forget it if it later goes
missing under the very same key.

## Details

### Source from `sandbox-keys/l11`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:2317`

Relative to crates/farhelm-helm/src/tensorlake. CONTRACT.md:178-181 (R-A9HEB) keeps legacy entries unknown until
reached. Trace a direct successful create from an old built snapshot with no key at build.rs:2451-2464. The preparer
reaches Running under the source lock at 2282-2317. The writes at 1090-1096 and records.rs:130-133 identify the machine,
and build.rs:2390-2394 identifies the new prepared snapshot only. The optional pre-save check at
key_check.rs:134-149,205-208 need never run. A later 404 for the missing source at build.rs:1616-1639 stays unconfirmed.
Record the source ID's missing fingerprint under exclusion after a confirmed clone from that ID, avoiding inference from
an ambiguous name recovery. Check the legacy source entry separately from the new prepared ID.

Suggested bucket: other, extra manual cleanup for upgraded recipes

Confidence: confirmed by source for direct successful creation and Running from the selected source, conditional on
later absence. No vendor observations.

Possible cover: none

Proposed drop: none

### Related evidence from `key-storage/l11`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1737-1753`

Relative to crates/farhelm-helm/src/. A prepared snapshot saved before fingerprint recording can still be fresh with
unchanged package version, source and age under a day (tensorlake/INTERNALS.md:215-216, tensorlake/mod.rs:126-134,
crates/farhelm-proto/src/lib.rs:486, workspace Cargo.toml version unchanged across the commit).
provisioning/tensorlake_add.rs:1694-1753 skips preparation and passes that source to the host create.
tensorlake/hosts.rs:704-766,772-785 records the host key and reaches Running without updating the recipe source. If no
pre-save check ran, tensorlake/build.rs:1616-1642 treats a later 404 as unconfirmed even under this key. Compare
tensorlake/CONTRACT.md:178-181 R-A9HEB. Record the matching source ID’s missing fingerprint under the source guard after
a confirmed direct clone, excluding ambiguous recovery. Follow-up confirmed the same-version premise at Cargo.toml:91
and crates/farhelm-proto/Cargo.toml:3. store.rs:6374-6384 preserves recipe JSON, environment/recipes.rs:309-313,357-361
defaults the missing map, and tensorlake/build.rs:631-641 plus environment/build.rs:446-469 reuse both cached layers
without provider writes. The host create guard is released at tensorlake/hosts.rs:822.

Suggested bucket: other, same-version upgrades and later absence. Confidence: confirmed by source for this conditional
path.

Possible cover: sandbox-keys/l11 covers preparation from the built snapshot. Consolidate with that record while also
addressing this host-create path, which bypasses preparation entirely.

Proposed drop: none
