# The installer: changing `install.sh`

Rules for changing `scripts/install.sh`: what it refuses before it changes anything, how it hands an older target to
that release's own installer, and how it compares versions. `scripts/test-install-sh.sh` is its integration harness.

## Summary

**Refusing before anything changes**

- R-79F3Y: The installer requires a recognized bundle at `~/Applications/Farhelm.app` to update it. A current-layout
  record may name a different Terminal link. Older layouts have separate checks below.
- R-C22GX: Beyond R-8C7DA, the installer refuses a release without the icon, or whose desktop program lacks the
  side-by-side marker text, before anything installed changes (staging exception in R-8C7DA).

**Older targets and versions**

- R-AZEA4: `install.sh` hands a target older than `HANDOFF_FLOOR` to that release's own checksum-verified installer,
  pinned to the resolved version, before changing anything.
- R-W7Z6R: `install.sh` compares versions with SemVer precedence in POSIX `sh`, digit strings of unbounded length,
  release above prereleases, `dev` below `rc`; `0.0.0-unreleased` is exempt from the handoff.

## Rules

### R-79F3Y: The ownership check

For the current layout the installer checks `Contents/.farhelm-installation` (R-P6SWG). The recorded Terminal link must
be an absolute path ending in `/farhelm`. It need not match today's link, since the home folder may have moved. Even a
copy from another account can pass this check. The update records the current home's link.

The one-time move from the older layout (which copied both binaries into `~/.local/bin` and the bundle) also accepts
that layout's record naming this bin directory, or the recordless bundle installers built before records existed, and is
done with Farhelm quit. Anything else is refused before anything changes.

enforced_by: check:scripts/test-install-sh.sh

### R-C22GX: Old releases are refused

Beyond R-8C7DA: the side-by-side marker is a fixed piece of the text the desktop program prints when its own version
folder is missing. The installer checks for it with `grep` on the downloaded binary, and a test in
`crates/farhelm-desktop/src/bundle.rs` ties the installer's text and the program's together. That text marks every
desktop build that understands the side-by-side layout.

enforced_by: test:crates/farhelm-desktop/src/bundle.rs::the_installers_release_marker_is_in_this_refusal,
check:scripts/test-install-sh.sh

### R-AZEA4: The handoff to an older release's installer

A target release older than the first build with this installer cannot do the locked work, so `install.sh` hands it to
that release's own installer. `HANDOFF_FLOOR` in `install.sh` is the lowest prerelease of the release that brought this
installer, so that release's dev builds and release candidates are never handed off. Once it has resolved the target
(from `FARHELM_VERSION`, or from `/latest`, which can be rolled back) and read the target's `SHA256SUMS`, and before it
creates or changes anything, it downloads `/<tag>/install.sh`, checks it against that file's `install.sh` entry, and
runs it with the same environment and `FARHELM_VERSION` pinned to the resolved release, exiting with its status.

Why: pinning the version keeps a `/latest` that moves meanwhile from making the old installer install a newer release
the old way.

enforced_by: check:scripts/test-install-sh.sh

### R-W7Z6R: Version comparison

Version numbers are compared as digit strings, so their length is unbounded. The comparison is semantic-version
precedence written in POSIX `sh` (a release sorts above its prereleases, `dev` below `rc`). The development version
`0.0.0-unreleased` is exempt from the handoff.

enforced_by: check:scripts/test-install-sh.sh, review
