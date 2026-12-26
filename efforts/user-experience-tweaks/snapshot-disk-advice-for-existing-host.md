# Snapshot preparation suggests enlarging a disk that cannot grow

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

A rebuild during setup can leave an existing sandbox too small for the snapshot. Increasing the recipe’s disk size helps
only a new sandbox.

## Details

In `crates/farhelm-helm/src/tensorlake/build.rs`, `create_preparer` writes one failure for both callers. Keep the two
sizes in that message. For an existing host, suggest rebuilding the snapshot to fit or replacing the host because its
disk cannot grow. For a new sandbox, suggest increasing the recipe’s disk size. No extra state is needed to give both
remedies.
