+++
participants = ["crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/notices","crates/farhelm-desktop/src/updater","packaging/installer","releasing","website"]
parts = ["app-updates","install-local","hosts-provisioning","feedback-announcements-help"]
+++

# The release site and release trust

What every installed Farhelm and every installer relies on from get.farhelm.io, and how releases come to be trusted: the
permanent site layout, signed checksums whose trusted comment names the version, the signed advisories file and its
format, the two-key release ring and how it rotates, and the rule that nothing in this repository's CI signs. The
release process that publishes to the site is under `releasing/`; how each client uses the site (the helm's payloads,
the updater, the installer) is in its own module and in the app-updates, install-local and hosts-provisioning parts.

## Summary

**The site layout**

- R-H8H0A: Every release is published on https://get.farhelm.io in a fixed layout that is a permanent contract with
  every client (list in detail).
- R-2KQ6T: Integrity never depends on where a payload redirect points, so hosting can move without touching clients.
- R-GX8S1: Releases from before get.farhelm.io are not published there, and nothing falls back to GitHub for a release
  the site lacks.

**Release trust**

- R-5EK31: Installed software accepts a `SHA256SUMS` only if any `RELEASE_KEY_RING` key verifies it with trusted comment
  exactly `farhelm v{version}`; payloads must match.
- R-KP123: CI never signs a release and no workflow step reads a signing key.
- R-RKPP6: The release workflow only builds, validates and publishes archives on GitHub; the maintainer signs
  `SHA256SUMS` and publishes to get.farhelm.io with tooling kept outside this repository.
- R-J87R8: Each release ring key stays one verbatim string literal in the source, because the off-repo signing tooling
  checks every ring key appears verbatim in every archive.
- R-GKAH3: The release key ring holds two keys, a primary that signs releases and a backup compiled in but kept offline;
  `RELEASE_KEY_RING` lists the primary first.
- R-GRZXE: The key CI once held is in no ring; releases built since do not trust it, while earlier releases' helms still
  trust it for their own version's payloads.
- R-XGRQ0: A release's signing key must be in that release's own ring and in the ring of the release before it.
- R-RSG7J: A key rotation replaces at most one ring key per release; a compromised key is retired the same way,
  promptly.
- R-H84Q1: Consecutive key rotations are spaced so daily automatic updates have time to carry apps across each one.

**Advisories**

- R-81DPC: `/advisories` and `/advisories.minisig` extend the permanent site contract without changing `/latest` or any
  release's checksum files.
- R-X62DS: Advisories are signed with prehashed minisign by any release-ring key with trusted comment exactly
  `farhelm advisories`; release signatures cannot be replayed as advisories.
- R-9J541: The helm fetches only its own version's release files and does not read advisories.
- R-K4KPC: The unsigned standalone installer is outside the advisories mechanism.
- R-22WB8: Advisories add no replay or freshness protection: the site operator can withhold newer advisories or replay
  an older signed snapshot (accepted gap).

**The advisories format**

- R-KT45Z: The advisories file is UTF-8 whose first line is exactly `farhelm advisories`; CRLF line endings and a final
  line without newline are accepted.
- R-9TXRQ: The advisories format has no version negotiation: unknown directives, empty lines and unknown content are
  ignored.
- R-96SHM: This release understands one directive, `revoked vX.Y.Z reason`: one ASCII space at each field boundary, then
  the rest of the line is a free-text reason.
- R-P2H0H: A `revoked` tag must be a stable SemVer tag; prereleases, build metadata and the development build are
  ignored, but a nonexistent stable tag is allowed.
- R-Y8SMQ: Known malformed directives are logged and ignored one by one; a line over 4096 bytes is malformed.
- R-G2GNW: When the same tag is revoked more than once, the last valid directive wins.
- R-4Q0XD: A revocation reason has control characters removed and is capped at 240 Unicode characters; a blank result
  makes the directive malformed.
- R-SHT87: The whole advisories file is capped at 64 KiB, which bounds lines and allocation.
- R-7X5A9: The advisories signature covers every byte, unknown lines included, so a truncated file cannot verify as a
  partial snapshot.
- R-0XPWX: Invalid UTF-8 or a wrong header refuses the whole replacement; a verified header-only file lifts all known
  withdrawals.

## Rules

### R-H8H0A: The permanent site layout

Every release is published on one origin, `https://get.farhelm.io`, in a fixed layout that is a permanent contract with
every client:

- `/latest` is one line naming the latest stable tag (never a prerelease; 404 before any release is published).
- `/<tag>/SHA256SUMS` lists, in `sha256sum` format sorted by name, the four payload archives (`farhelm` for x86_64
  Linux, arm64 Linux and Apple-silicon macOS, and the macOS `farhelm-desktop`) and that release's `install.sh`. Some
  older releases also list `tmux-x86_64-unknown-linux-musl` and `tmux-aarch64-unknown-linux-musl`; clients look entries
  up by name.
- `/<tag>/SHA256SUMS.minisig` is the minisign signature over it, with trusted comment exactly `farhelm <tag>`.
- `/<tag>/install.sh` is the installer signed with the release.
- `/<tag>/<payload>` for each payload is a temporary redirect to wherever the archive is hosted (today the GitHub
  release).

`<tag>` is `v` plus the version, prereleases included. The installer's interface to the desktop updater is part of this
contract (R-92E25), and so are the advisories files (R-81DPC).

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::the_committed_fixture_release_is_internally_consistent,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::parse_sums_accepts_sha256sum_output_and_rejects_everything_else,
test:crates/farhelm-desktop/src/updater.rs::the_latest_release_comes_from_the_site, check:scripts/test-install-sh.sh,
review

### R-2KQ6T: Redirects carry no trust

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::a_redirected_asset_is_followed_and_still_verified

### R-GX8S1: No GitHub fallback

Beyond R-ZEF7X (the installer refuses a release get.farhelm.io does not publish): the same holds for every client.
Releases from before get.farhelm.io are not published there, and nothing falls back to GitHub for a release the site
does not have.

Why: those releases' checksums were signed by a key CI could read.

enforced_by: review

### R-5EK31: The ring and the trusted comment

Installed software trusts a ring of public keys compiled into both shipped binaries (`RELEASE_KEY_RING` in
`crates/farhelm-helm/src/provisioning/release_payloads.rs`): a `SHA256SUMS` is accepted when its signature verifies
under any key in the ring and its trusted comment is exactly `farhelm v{version}` for the version being installed, and
then each payload must match its listed SHA-256. A release tag is `vX.Y.Z` and already carries the `v`, so the comment
is `farhelm` plus the tag verbatim.

Why: the signature otherwise authenticates only the contents of `SHA256SUMS`, which name no version, so whoever serves
the release URL could replay an older release's valid manifest and assets at a newer version's URL and downgrade every
host that helm provisions.

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::a_sha256sums_signed_for_another_version_is_refused,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::a_multi_key_ring_accepts_any_member_and_nothing_else,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::an_asset_whose_bytes_do_not_match_sha256sums_is_refused,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::signing_and_verification_agree_on_the_tag_convention

### R-KP123: CI never signs

No CI job signs anything, and no workflow step reads a signing key.

Why: agents working on this repository can push to main and run workflows, so any key CI could read would be a path from
an agent's push to code running on users' machines.

enforced_by: review

### R-RKPP6: Signing and publication happen off-repo

The release workflow builds and validates a release and publishes its archives on GitHub (the workflow still named
`.github/workflows/sign-sums.yml` only validates). The maintainer then signs the release's `SHA256SUMS` and publishes
the release on get.farhelm.io from a trusted host, using tooling that deliberately lives outside this repository.

Why: agents must not be able to author the signing and publication tooling.

enforced_by: review

### R-J87R8: Ring keys stay verbatim literals

The maintainer's signing tooling refuses to sign a release unless every ring key string appears verbatim in every
archive. That is why each key in the ring stays one verbatim string literal in the source, not assembled or encoded.

enforced_by: review

### R-GKAH3: A two-key ring

Both keys were generated on the maintainer's trusted host.

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::the_built_in_key_ring_matches_the_committed_key_files,
review

### R-GRZXE: The retired CI key

That key was held by CI before signing moved off CI.

enforced_by: review

### R-XGRQ0: What constrains a key rotation

Two facts constrain rotation. The helm verifies its own release with its own ring, so a release's signing key must be in
that release's own ring, or the release cannot provision hosts. An app updates by verifying the next release with the
ring it already has, so the signing key must also be in the ring of the release before it.

enforced_by: review

### R-RSG7J: One key per release

To retire the primary A of ring {A, B}, the next release carries {B, C} and is signed with B, and B becomes the primary.

enforced_by: review

### R-H84Q1: Rotations are spaced

Why: an app more than one rotation behind cannot verify the latest release.

enforced_by: review

### R-81DPC: Advisories extend the site contract

enforced_by: review

### R-X62DS: The advisories signature

The advisories signature is prehashed minisign, authenticated by any key in the release ring, with trusted comment
exactly `farhelm advisories`. `farhelm_helm::verify_signed_metadata` shares the checksum verifier's whole-ring and
purpose authentication, so a release's `farhelm <tag>` signature cannot be replayed as advisories.

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::signed_metadata_checks_the_whole_ring_and_exact_purpose,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::signed_metadata_refuses_a_forged_matching_purpose,
test:crates/farhelm-desktop/src/updater/advisories.rs::authentication_refuses_every_wrong_envelope

### R-9J541: The helm does not read advisories

Beyond R-WE41H (advisories do not affect the standalone installer, the helm or remote hosts): the helm continues to
fetch only its own version's files.

enforced_by: review

### R-K4KPC: The standalone installer is outside advisories

Beyond R-WE41H: the standalone installer, which is unsigned, does not take part in advisories.

enforced_by: review

### R-22WB8: No replay protection for advisories

Beyond R-9NH0P (advisory replay protection is outside the advisories behavior): advisories keep the release site's
existing replay boundary. Whoever operates the download site can withhold newer information or replay an older
authenticated snapshot; no sequence storage or freshness guarantee is added.

Why: withdrawals guard against publishing mistakes, not against an attacker who controls the download site.

enforced_by: review

### R-KT45Z: The advisories header and line endings

The signed `/advisories` file is UTF-8. Its first line is exactly `farhelm advisories` (the header).

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::only_valid_text_and_the_fixed_header_can_replace_memory

### R-9TXRQ: No format negotiation

Why: newer publishers can extend the file without disabling old clients.

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::a_future_file_authenticates_and_ignores_unknown_directives,
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-96SHM: The revoked directive

Exactly one ASCII space separates each field, and the rest of the line after the tag is a free-text reason.

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-P2H0H: Which tags can be revoked

Only stable SemVer tags are accepted in a `revoked` directive; prerelease tags, tags with build metadata and the
development build are ignored. A stable tag that names no existing release is allowed.

Why: the client has no release registry to check it against.

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones,
review

### R-Y8SMQ: Malformed directives

A known directive that is malformed is logged and ignored individually; the rest of the file still applies. Any line
longer than 4096 bytes is malformed.

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-G2GNW: The last valid duplicate wins

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-4Q0XD: Revocation reasons

A reason that is blank after control characters are removed is malformed, so the directive is logged and ignored.

enforced_by: test:crates/farhelm-desktop/src/updater/advisories.rs::reasons_drop_controls_and_stay_bounded,
test:crates/farhelm-desktop/src/updater/advisories.rs::malformed_directives_are_ignored_without_losing_valid_ones

### R-SHT87: The file size cap

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::only_valid_text_and_the_fixed_header_can_replace_memory

### R-7X5A9: The signature covers every byte

enforced_by: test:crates/farhelm-desktop/src/updater/advisories.rs::authentication_refuses_every_wrong_envelope, review

### R-0XPWX: Whole-file refusal and the empty file

A file that is not valid UTF-8, or whose header is wrong, refuses the entire replacement, and the previous verified
state stays. A verified file that holds only the header is valid and lifts every known withdrawal.

enforced_by:
test:crates/farhelm-desktop/src/updater/advisories.rs::only_valid_text_and_the_fixed_header_can_replace_memory
