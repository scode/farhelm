# Staging cleanup test still passes if the sweep starts following symlinks

Reviewed commit: 95e2e7b42821ce47cd1268fb8513d844c012e882

## TLDR

The regression test can stay green if cache cleanup starts removing links to older files.

## Details

Review release-1/l3 at 95e2e7b42821ce47cd1268fb8513d844c012e882

crates/farhelm-helm/src/provisioning.rs:19143-19166 ages the link itself without following it. Lines 19191-19196 create
a fresh regular target, omitted at 19206-19214. Compare crates/farhelm-helm/src/provisioning/payloads.rs:415-434. If
metadata lookup follows links, the target passes the regular-file and single-link checks but is younger than the hour at
line 52. Cleanup skips it and the assertions at provisioning.rs:19246-19257 pass. Age the target as well so the age
check cannot mask losing no-follow behavior. The current production sweep uses symlink_metadata.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: Commit mentions staging-sweep-hard-link-test-too-fresh.
