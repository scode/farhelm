# A recipe Rebuild can upload through the old address after a successful address repair during download

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

A container image rebuild that was downloading Farhelm when its host moved can fail on the obsolete address. The user
must repeat the build.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l16` at `crates/farhelm-helm/src/environment/podman/build.rs:505–510`.

Source only. Under crates/farhelm-helm/src/, environment/podman/build.rs:488–510 drops the source guard, resolves the
place once and passes its route to the installer. provisioning/snapshot_preparer.rs:75–115 clones the route into the
plan before prepare_payloads and reuses it for separate one-shot operations afterwards (R-GYNR5). hosts.rs:1211–1221 now
permits changing that referenced place during this wait. The recipe work uses a separate key
(crates/gui/farhelm-gui/src/operations.rs:574–575) and no place provisioning guard. If the old name stops working during
download and the user saves the working name, subsequent installer commands still target the old name. Trace through
execute_install_action after the download. Have the provider refresh the preparer's place route against its bound
identity before resuming remote work or restart preparation on a route change.

Suggested bucket: other. Rebuild failure with the previous pair retained.

Confidence: confirmed by source conditional on the old route becoming unavailable.

Possible cover: Related to updates-1/l15, but this installer has no Update registration or revalidation path. R-3GXKQ
assigns the provider the route. R-XRANJ covers previously prepared discovery and place checks, not later installation.

Proposed drop: none
