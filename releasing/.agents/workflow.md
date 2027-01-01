# The release workflow

Only a new version tag starts publication. The tag and the rehearsal branch use the same read-only
`.github/workflows/release-candidate.yml` at the event commit. Never run a rehearsal by tagging.
`.agents/run-all-tests.md`, "4. Release gate and CI in GitHub", describes the branch and companion CI run.

## Before a tag

Use the source revision's build procedure. For a stack that still contains the old dist workspace use that revision's
version bump (including the desktop manifest) and pre-tag checks. Its GitHub inventory includes the old manifest,
checksum sidecars and potentially a combined checksum. Use current signing boundaries and tell the maintainer which
layout applies. Never run historical signing commands.

For current sources bump the root workspace version and refresh the lockfile. Run
`python3 releasing/candidate.py preflight vX.Y.Z` with the actual tag, including any RC or dev suffix. Inspect the
announcement and four archive names. The rehearsal accepts the unreleased sentinel. It cannot exercise a real tag or
public write.

## What a green run means

Rustup reads the pinned compiler from the checkout. Native Linux builders install musl-tools for SQLite. Mac builds
produce both archives. Linux tests, Mac CLI tests and Mac desktop tests have separate runners. The privileged CentOS
fixture and rootless Podman use test builds. Keep those machines separate from the ones supplying release bytes. Trust
includes the runner providers and images, actions, apt repositories and pinned Rust inputs. The Linux test job runs on
`boat-xlarge` (32 GB) and caps Cargo at three concurrent compilers, because cold test builds lost rustc to SIGKILL on
`boat-large` (16 GB) even with that cap. The x86 release build stays on `boat-large`. If capacity is unavailable, future
tags can switch to `ubuntu-latest` for x86 or `ubuntu-24.04-arm` for ARM. Existing tags keep their runner choices.

Assembly checks all four archives and runs the x86 CLI. Mac and ARM runners check their own CLI. The verdict requires
all test and producer jobs, archive hashes and the candidate inventory. Only the publisher has write access. After
upload the public validator downloads the exact GitHub assets, checks them again and prints the four hashes plus the
tagged installer hash. Compare any notes warning against approved text before handoff. The GitHub Release carries only
the four archives. No signing keys belong in CI. The maintainer separately signs and publishes on get.farhelm.io.

## Signing handoff

Check the workflow in the tagged commit. Older workflows without the checksum upload use their own checks and digest
log. For tags with the upload, require the latest attempt of the tag push's `Release` run to succeed for the exact tag
and commit, including successful public validation and `ready`. A release can be visible while verification is still
running. Hand over the tag, full commit SHA, GitHub Release ID, attempt URL and artifact link from that attempt's
`ready` log or summary.

The Actions artifact `validated-checksums-<run_id>-<attempt>` uses the validator's attempt number. A retry of `ready`
alone can reference an earlier upload. Match the linked ID to the run and commit. Never select by newest name. Discard
earlier evidence after release recreation, even if the run ID and commit are unchanged.

Download the ZIP with authenticated Actions read access. It must contain only `SHA256SUMS`. The separate signing
environment should verify the tag and run binding, fetch `scripts/install.sh` by commit SHA and hash it as `install.sh`
alongside the four public downloads. Sort by basename in byte order. Each line has 64 lowercase hex digits, two spaces,
the basename and LF, including the last line. Compare all five lines byte for byte. Stop on any discrepancy.

After comparing the bytes, immediately before signing, look up the current release by tag. Compare its top-level numeric
`id` with `release_id=<decimal>` from the successful `ready` line. Stop on a missing or different ID even if all five
hashes match. Require fresh validation of a recreated release. Only the independently generated file is eligible for
signing.

## Recovery

Inspect the tag, drafts, release and site before retrying. Never delete or reuse a tag. A source fix, a signed release
or anything already published on the site requires a new version. For transient failures before signing:

- No release yet and candidate inputs intact: rerun failed jobs and dependents. Artifact IDs may come from earlier
  successful attempts of this same run. If inputs are missing or expired, rerun all jobs. Artifacts use repository
  retention. If the run can no longer be retried, fix forward.
- Publisher failed: inspect for partial uploads including a draft. Only the maintainer may remove the release (never its
  tag). Once absent, retry the failed publisher with intact inputs.
- Release intact: retry a transient validator failure alone with its dependents. Resolve unexpected prose edits against
  approved text. Never delete a release to repair prose.
- Missing checksum upload or ID: stop the handoff. With an intact candidate, rerun validation and its dependents. If the
  candidate also expired, validation cannot recover it. Fix forward with a new version unless the maintainer chooses
  recreation of the unsigned release while the run is still retryable. Never rerun the publisher against an existing
  release.
- Release needs recreation: only the maintainer may delete the release. Rerun all jobs. Retrying a failed validator
  alone cannot recreate it. Reapply approved stable notes after the recreated release passes.
