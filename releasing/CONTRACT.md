+++
summary = "The release pipeline and procedure: targets, parallel validation, artifact validation before signing, version sentinel, changelog."
depends = ["crates/farhelm","crates/farhelm-desktop","crates/farhelm-desktop/src/updater","crates/farhelm-helm","packaging"]
wire_depends = ["crates/farhelm-helm/src/store","crates/farhelm-supervisor/src/store","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/hosts","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/notices","crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/terminal-host","packaging/installer","website"]
implements = ["app-updates","install-local","durability-and-upgrades"]
implements_rules = ["R-WSXKJ","R-HYST4"]
[[owns]]
path = ".github/workflows/release-candidate.yml"
tag = "permanent"
reason = "read-only release gate and archive producers"

[[owns]]
path = ".github/workflows/rehearse.yml"
tag = "permanent"
reason = "nonpublishing branch entry for the candidate workflow"


[[owns]]
path = ".github/workflows/release.yml"
tag = "permanent"
reason = "tag release entry; GitHub requires the location"

[[owns]]
path = ".github/workflows/sign-sums.yml"
tag = "permanent"
reason = "publish-time release validation gate called by release.yml"

[[owns]]
path = "CHANGELOG.md"
tag = "permanent"
reason = "release changelog; curated by the release flow"

[[owns]]
path = "scripts/check-release-archive.py"
tag = "move"
reason = "validates a published archive before signing; shared by assembly and public verification"

[[owns]]
path = "scripts/check-static-elf.sh"
tag = "permanent"
reason = "release gate's static-ELF verdict, also used by devbuild and provisioning test scripts"

[[bookkeeping]]
path = "releasing/changelog.d/"
reason = "changelog fragments and the README describing them: draft notes the stable release curates and deletes; their content is no rule, and the code change they describe routes on its own"

[[bookkeeping]]
path = "CHANGELOG.md"
reason = "curated release notes: the release procedure (releasing/AGENTS.md) governs the file's wording and format and R-T9XA9 keeps published sections as published, both still listed for it; no dependency, product part or shared contract governs its lines, and the changes it describes route on their own"
+++

# Releasing: what a release is and carries

What the release pipeline promises the installer, the helm's provisioning and the updater: which artifacts a release
ships, how an untagged build is told apart from a release, and what the GitHub release may carry. The procedure that
drives a release is `releasing/AGENTS.md`.

## Summary

**What a release ships**

- R-ZZPTT: Beyond R-8QWNH, no Linux desktop artifact ships; only `farhelm` ships for Linux, as static musl, and on Linux
  the desktop app is run from a build.
- R-N1QHZ: The Linux hosts provisioning can reach are bounded by the release's Linux target list (the musl targets of
  R-VR36A).
- R-46SJX: The GitHub Release carries exactly four archives. The installer and signed checksums belong on the site.
- R-WEVMD: Only a new tag with a successful candidate verdict may upload release assets. Rehearsals never publish.
  Signing handoff requires public verification, the GitHub Release ID and the unsigned checksum artifact in Actions.
- R-Q0D7T: Before `SHA256SUMS` is signed, release validation runs the published Linux x86_64 `farhelm` and requires its
  `--version` to be exactly `farhelm <version>` and its `farhelm internal build-info` output (R-AT403) to be, byte for
  byte, the tag's version as a release build.

**Releases and untagged builds**

- R-X8329: Outside the tagged release commit, the workspace version is the fixed sentinel `0.0.0-unreleased`, and
  release commits never land on main.
- R-RWWQV: An untagged build never claims to be a release: its version readout says so, and an untagged build compiled
  with the release-build mark (R-DT3KE) refuses its default payload download before any request.

## Rules

### R-ZZPTT: No Linux desktop artifact

Beyond R-8QWNH (on Linux the desktop app has no installer and no updates and is run from a build): the release ships no
Linux desktop artifact. The only Linux artifacts are `farhelm`, as static musl binaries (R-VR36A, R-MMY0M).

enforced_by: review

### R-N1QHZ: Provisioning follows the target list

Remote provisioning (R-1GV0H) can install onto exactly the platforms the release builds artifacts for; on Linux those
are the musl targets of R-VR36A.

enforced_by: review

### R-46SJX: What the GitHub release may carry

Require all four nonempty uploaded archives and no other assets. Compare each downloaded file with its approved
candidate (R-BG01Y). The maintainer publishes the signed checksum file separately.

enforced_by: lint:.github/workflows/sign-sums.yml::SHA256SUMS and its signature belong on get.farhelm.io, review

### R-WEVMD: Publication waits for a complete candidate

Run tests and builds concurrently. Before any GitHub Release upload require preflight, every test and builder, native
CLI verification and assembly to succeed on the triggering commit. A missing or skipped job, output or archive blocks
publication. Only the tag publisher has write access. Require successful public verification before signing handoff. The
validator must upload one unsigned five-line `SHA256SUMS` as an Actions artifact covering the verified public archives
and the triggering commit's installer. Require both the artifact ID and the numeric GitHub Release ID from the same
listing that supplied the verified assets before declaring the release ready.

enforced_by: check:releasing/test-candidate.py, check:releasing/test-publication.py, review

### R-Q0D7T: The published binary proves it is a release build

Before signing `SHA256SUMS`, release validation (`.github/workflows/sign-sums.yml`) executes the published Linux x86_64
`farhelm` artifact and requires `--version` to match `farhelm <version>` and `farhelm internal build-info` to print the
exact bytes `version=<version>\nrelease-build=yes\n`.

Why: a build job that lost the release mark (R-DT3KE) still produces a valid static executable whose helm has no host
payloads by default; running the artifact is the only check that tells the two apart.

enforced_by: lint:.github/workflows/sign-sums.yml::Prove the published farhelm is release-shaped, review

### R-X8329: The version sentinel

The workspace version number is `0.0.0-unreleased` everywhere outside the release commit a tag points at.

enforced_by: lint:Cargo.toml::version = "0.0.0-unreleased", review

### R-RWWQV: Untagged builds say so

An untagged build compiled with the release-build mark (R-DT3KE) refuses its default payload download, before making any
request, instead of provisioning hosts with some real release's binaries.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::production_payloads_selects_by_payload_selection_and_release_build, review
