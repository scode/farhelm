# Persistence tests miss reopening this Farhelm’s record and changing only a container’s state directory

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A regression that forgets which hosts this Farhelm managed on restart could stop automatic updates without breaking the
test that promises to cover it.

## Details

### Source from `host-connection/f3`

Change under review: 6e604e9dd1fe1ccd54c834e66159f0b1a6abeb8c

Location: `crates/farhelm-helm/src/store.rs:21600`

crates/farhelm-helm/src/store.rs:21588-21605 specifies survival for both records. It reads ThisFarhelm in the same open
store, then overwrites it with Other before dropping the store. Only Other is asserted after reopening. The schema test
at :21790-21819 reads newly migrated values then clears used before reopening it. manager.rs:12404-12428 restarts with
Other on a cloned store. An open-time reset of only ThisFarhelm for current-schema entries escapes these checks. Reopen
with one host of each kind and assert both.

Synthesis found another independent missing case in the same persistence test group.
crates/farhelm-helm/src/store/podman.rs:1747-1789 always passes the same example state directory. Removing the
remote_state_dir comparison at :762 leaves the test green when the container state directory alone changes. The sandbox
test at store.rs:21711-21729 checks both but exercises different SQL. Vary only the state directory for the container
too.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none. Proposed drop: none.
