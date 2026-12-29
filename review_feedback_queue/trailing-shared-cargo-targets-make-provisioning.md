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

## Review through 9fd21953

Concurrent builds sharing Cargo output can replace a provisioning or Claude host test binary between build and use.

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review host-proof/l7 at `scripts/claude-host-proof/run.py:26-37`.

Revised to verify the replacement premise against published stable Cargo source.
https://doc.rust-lang.org/stable/nightly-rustc/src/cargo/compiler/artifact.rs.html#20-45 sets the integration test
variable from bin_link_for_target.
https://doc.rust-lang.org/stable/nightly-rustc/src/cargo/compiler/build_runner/compilation_files.rs.html#417-441 and
lines 504-523 use the profile artifact directory and binary name.
https://doc.rust-lang.org/stable/nightly-rustc/src/cargo/compiler/mod.rs.html#716-738 calls link_or_copy.
https://doc.rust-lang.org/stable/nightly-rustc/src/cargo_util/paths.rs.html#613-681 skips the same file but removes an
existing distinct destination and links or copies the new file. Thus a later successful different build sharing
debug/farhelm can replace that name without modifying any already mounted inode.
scripts/claude-host-proof/run.py:26-37,156 waits for Cargo to exit, then 115-129 stages and mounts by name. Lines 87-97
start the scripted client which opens the embedded path for each host via
crates/farhelm/tests/terminal_host_support/mod.rs:26-27,113-115 and
crates/farhelm/tests/claude_host_proof.rs:130,153-166. Verify by following the pathname from build completion to these
later opens. Give the proof a dedicated target directory per checkout or pin both artifacts during the build and use
them throughout.

Reviewer priority — other, maintainer test attribution only. Confidence: confirmed by source under the stated shared
output condition. No runtime observation.

Possible overlap — INTERNALS.md:405-409 R-6HKFY excludes overlapping runs in one checkout only. AGENTS.md:81-82 allows
separate workspaces to share CARGO_TARGET_DIR.
