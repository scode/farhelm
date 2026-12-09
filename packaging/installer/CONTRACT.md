+++
summary = "The standalone installer install.sh: Farhelm.app assembly, handoff to older releases, the forwarder text, ownership record writes."
depends = ["crates/farhelm-proto","crates/farhelm-supervisor"]
implements = ["install-local","app-updates","durability-and-upgrades"]

[[owns]]
path = "docs/install_uninstall.md"
tag = "permanent"
reason = "user-facing install/update/uninstall document P0084 requires; stays in docs/"

[[owns]]
path = "scripts/fixtures/install-v0.27.0.sh"
tag = "permanent"
reason = "verbatim v0.27.0 installer for the handoff test; spec-for's old-citation exemption names scripts/fixtures/ by path"

[[owns]]
path = "scripts/install.sh"
tag = "move"
reason = "the shipped installer; product code, not tooling"

[[owns]]
path = "scripts/test-install-sh.sh"
tag = "move"
reason = "integration harness for install.sh"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "6 one-line rule summaries put the summary at 26% of the file, over the 15% share"
+++

# The installer: what `install.sh` promises

What the standalone installer, `scripts/install.sh`, promises the user and the releases on either side of it. It does
the download, verification, release checks and handoff itself, and hands the locked work on the bundle to the target
release's `farhelm internal install`.

## Summary

- R-BT3NF: Beyond R-5M9VZ, the macOS-only `install.sh` installs into `~/Applications/Farhelm.app` (bundle identifier
  `org.scode.farhelm.desktop`), and `~/.local/bin/farhelm` is a symlink to the bundle's forwarder.
- R-QSWBR: The bundle gives Farhelm its launcher identity, including Launch Services' single-instance activation (list
  in detail).
- R-KR3ZZ: A fresh install builds the bundle privately and renames it into place; an update changes the existing bundle
  in place, never replacing it.
- R-AHHJP: After its own locked install work returns, `install.sh` touches the bundle and re-registers it with
  `lsregister -f`.
- R-9VYV9: Only one installer run changes the bundle at a time: a run that finds `~/Applications/.farhelm-app.lock`
  held, or left unmarked by an older tool, refuses; whether a marked one left by an interrupted run refuses is undecided
  (open question).
- R-DZRB6: Older installers accept the extended ownership record by its first two fields and rewrite it in two-field
  form, so a downgrade leaves the record they expect.

## Rules

### R-BT3NF: Where the installation lives

Beyond R-5M9VZ: `install.sh` is macOS-only. It puts the app and CLI pair into `~/Applications/Farhelm.app`, which is the
whole installation: the side-by-side layout, an Info.plist (bundle identifier `org.scode.farhelm.desktop`) and the icon
shipped in the desktop archive. `~/.local/bin/farhelm` is a symlink to the bundle's forwarder, for terminal use.

enforced_by: check:scripts/test-install-sh.sh

### R-QSWBR: The bundle's launcher identity

The bundle gives Farhelm Spotlight and Alfred launchability, a Dock icon, a Cmd-Tab name, and Launch Services'
single-instance activation.

Why: relaunching must activate the running app instead of racing it for the embedded helm's state.

enforced_by: review

### R-KR3ZZ: Fresh installs rename, updates change in place

A fresh install builds the bundle in a private directory beside the public name and renames it into place. An update
changes the bundle in place, as the side-by-side layout describes.

Why: a running app survives in-place changes but not having its bundle replaced.

enforced_by: check:scripts/test-install-sh.sh

### R-AHHJP: Launch Services learns the new version

`install.sh` does this as its own step after the locked work returns.

Why: Spotlight and Launch Services otherwise keep showing the old version.

enforced_by: review

### R-9VYV9: One installer run at a time

Common ground: only one run changes the bundle at a time, and a run that finds `~/Applications/.farhelm-app.lock` held,
or left behind unmarked by an older tool, refuses.

open-question: I0717.6 says "a run that finds `~/Applications/.farhelm-app.lock` held, or left by an interrupted run,
refuses"; I0735.5 says "A marked leftover is removed (the kernel lock proves no newer tool holds it); an unmarked one is
an older tool's and refuses as before". Today the code follows I0735.5: the locked install refuses a busy kernel lock;
once it holds the kernel lock, it removes a marked leftover lock folder and refuses an unmarked one
(`crates/farhelm-supervisor/src/installation/mod.rs`, `CompatLockFolder`). Does a marked lock folder left by an
interrupted run make the next installer run refuse? I0736.11 also says clearing a killed run's "marked lock folder at
the next run" is a start-up sweep that "was approved as part of the race-free installer design" (R-1172X). The other
side is R-3WG6J. Old precedence, not a resolution: the dated maintainer approval recorded in I0736.11 (R-1172X) covers
clearing a killed run's marked lock folder at the next run, which favours I0735.5's side.

enforced_by: check:scripts/test-install-sh.sh, review

### R-DZRB6: The ownership record survives a downgrade

enforced_by: check:scripts/test-install-sh.sh
