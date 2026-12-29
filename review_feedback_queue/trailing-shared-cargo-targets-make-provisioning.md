# Shared Cargo targets can still make provisioning tests install another checkout’s binary

Reviewed commit: de5b4884fd265709f9fcda393bdd731ef7c521a6

## TLDR

A local test can pass against another checkout’s build, or fail because the two builds differ, when workspaces share
build output.

## Details

Review hosts-5/l3 at de5b4884fd265709f9fcda393bdd731ef7c521a6

The change fixes missing and previously stale builds but retains a concurrency gap.
crates/farhelm/tests/provisioning_real.rs:18-37,788 stores a path to the profile binary. Lines 856-858 and
crates/farhelm-helm/src/provisioning/installation.rs:38-42 stage it later. After session creation
provisioning_real.rs:1101 opens that profile path again to construct the update. A second workspace can finish a build
into the shared profile between those reads. Nextest runs tests after Cargo finishes building, and the recorder's
private directory lock (scripts/record-test-run.py:1527-1560) does not lock Cargo output. See .agents/machine.md:21-23
allowing shared targets and scripts/test-provision-centos.sh:275-278 for the isolated alternative. The same
cross-workspace race is documented by scripts/test-provision-centos.sh:63-66, which isolates that leg only. This is
residual exposure from the old path lookup, not a newly introduced concurrency regression. Verify by tracing both opens
and the target selected by each workspace. Use a per-checkout target for these runs or reserve the output through a
per-run copy at build time, then use that copy throughout.

Suggested bucket: other, maintainer test validity only. Confidence: likely, depends on overlapping builds with the same
target and profile. Static review only.

Possible coverage: INTERNALS.md:401-407 R-6HKFY excludes concurrent runs in one checkout only.
