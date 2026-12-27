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
includes the runner providers and images, actions, apt repositories and pinned Rust inputs. Boat test jobs cap Cargo at
three concurrent compilers after two cold builds lost rustc to SIGKILL. Boat large has eight vCPUs and 16 GB. If
capacity is unavailable, future tags can switch to `ubuntu-latest` for x86 or `ubuntu-24.04-arm` for ARM. Existing tags
keep their runner choices.

Assembly checks all four archives and runs the x86 CLI. Mac and ARM runners check their own CLI. The verdict requires
all test and producer jobs, archive hashes and the candidate inventory. Only the publisher has write access. After
upload the public validator downloads the exact GitHub assets, checks them again and prints the four hashes plus the
tagged installer hash. Compare any notes warning against approved text before handoff. The GitHub Release carries only
the four archives. No signing keys belong in CI. The maintainer separately signs and publishes on get.farhelm.io.

## Signing handoff

Require the tag push's successful `Release` run, including `validate / validate` and `ready`, for the exact tag and
commit. A release can be visible while public verification is still running. Hand over the tag, full commit SHA, run URL
and the unsigned checksum artifact linked by `ready`. On older workflows without this artifact, use the tagged
workflow's checks and digest log.

The Actions artifact `validated-checksums-<run_id>-<attempt>` contains only `SHA256SUMS`. Use the successful validator's
attempt. Retrying just `ready` can reuse an earlier upload. Match the artifact ID to the run and commit. Never select by
newest name. If the artifact is missing or expired, rerun validation and its dependents with intact inputs before
handoff. A failed upload or a missing ID blocks handoff.

The separate signing environment should verify the run and tag binding, fetch `scripts/install.sh` by commit SHA, and
independently hash that file as `install.sh` and the four public downloads. Compare all five sorted lines byte for byte
with the unsigned file. Stop on any discrepancy. The artifact supplies comparison evidence only.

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
- Release needs recreation: only the maintainer may delete the release. Rerun all jobs. Retrying a failed validator
  alone cannot recreate it. Reapply approved stable notes after the recreated release passes.
