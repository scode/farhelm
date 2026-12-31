+++
kind = "area"
scope = "Standalone installer (Mac app only for now), install layout, trust of get.farhelm.io, installer file ownership, farhelm uninstall scope, prerequisites, locks, interrupted runs, acceptance coverage, docs/install_uninstall.md obligation"
+++

# Installing and uninstalling Farhelm locally

The standalone installer (`scripts/install.sh` and the installer it hands off to) and `farhelm uninstall`, as the user
running them sees them: what is installed where, what the installer trusts, which files each may touch, what uninstall
keeps, what the user must do first, and how both behave when interrupted or run at the same time. The installed desktop
app's own updater is in the app-updates part; what an update must keep working across versions is in the
durability-and-upgrades part; setting up, updating and uninstalling remote hosts is in the hosts-provisioning part. The
uninstall command's own contract (`crates/farhelm/src/uninstall/CONTRACT.md`) and the installation layout's
(`crates/farhelm-supervisor/src/installation/CONTRACT.md`) add how these promises are kept.

## Summary

**Where the installer runs**

- R-RXPZT: The standalone installer temporarily supports only a Mac installing the desktop app on Apple silicon (Rosetta
  included); other OSes are refused before any download or change.
- R-EBW48: Beyond R-AK428 (on Linux the desktop app runs its own helm), the installer limit does not limit Linux
  elsewhere: Linux stays supported for session hosts (provisioned over SSH).
- R-AK428: On Linux, as on a Mac, the desktop app runs its own helm.
- R-BC7FK: On a Mac the installer supplies the desktop app, which manages its own helm and local supervisor.
- R-8QWNH: On Linux the desktop app has no installer and no updates and is run from a build.
- R-G90Z4: Beyond R-8QWNH (on Linux the desktop app has no installer and no updates and is run from a build), how the
  Linux desktop app is packaged is not specified yet (accepted gap).
- R-EGY13: Beyond R-8QWNH (no installer for the Linux desktop app), the standalone installer's not covering it is
  temporary (accepted gap).
- R-T564M: Package-manager installations are outside the initial scope (accepted gap).

**Installing**

- R-NW21E: The installer runs as the current user without root.
- R-5M9VZ: On the Mac, `~/Applications/Farhelm.app` is the whole installation and for now the only user-facing launch
  path; `~/.local/bin/farhelm` is only a link into it; no custom install directory. On success the Mac installer tells
  the user to keep Farhelm in Applications in their home folder for updates, including after a successful handoff to an
  older installer, without promising that older releases can update themselves.
- R-8C7DA: Releases that cannot be updated while running, or that lack the app resources, are refused before anything
  installed changes.
- R-VERDV: Installation does not create or start services; the desktop app manages its own helm and local supervisor.
- R-1JJ7G: An installation has an equally discoverable removal path: the installation instructions document
  `farhelm uninstall`, and a successful installer run prints that command.

**What the installer trusts**

- R-3SHMM: The hand-run installer trusts get.farhelm.io over HTTPS only and checks archives against its SHA256SUMS, but
  does not verify the release signature itself.
- R-B85A8: Beyond R-3SHMM (a hand-run install.sh trusts get.farhelm.io over TLS and the `SHA256SUMS` it serves), the
  release signature does not protect the first download of Farhelm (accepted).
- R-ZEF7X: A release get.farhelm.io does not publish is refused, with no fallback source; releases from before
  get.farhelm.io existed are not published there.
- R-63H9W: `FARHELM_RELEASE_BASE_URL` has no effect on the installer; an exported value never redirects an install.

**What the installer may replace**

- R-S8460: The installer never destroys a file merely because its name matches something the installer writes (the same
  ownership rule as removal; reserved temporary names in R-EFR1A, older releases' installers in R-755GB).
- R-7E97J: The installer changes Farhelm.app only when it can show it built it, and replaces old-layout ~/.local/bin
  copies of farhelm/farhelm-desktop only when their checksums match the ownership record (older releases' installers in
  R-755GB).
- R-YJSNC: Anything else at `~/.local/bin/farhelm` is kept under a visible name and reported, the install proceeds, and
  no crash or interruption point may lose it.
- R-EFR1A: Once the installer recognizes Farhelm.app as its own, everything inside it (old versions and user additions
  included) and its reserved temporary names are its to replace or remove (accepted gap in detail).
- R-B23K1: The whole-bundle rule does not change how a bundle is recognized or how anything outside the bundle and the
  reserved names is treated.

**Updating**

- R-B2P89: Re-running the installer updates an installation at or above the release's upgrade floor; it defaults to the
  latest stable release, and `FARHELM_VERSION` picks any release including prereleases.
- R-DPG2Z: An installation below the floor is refused before the update starts, with steps: stop sessions and terminals,
  quit Farhelm, run `farhelm uninstall`, then the installer.
- R-WEQJZ: A release too old to have uninstall needs its app and installed command files removed by hand, as the
  installation documentation describes.
- R-E48FV: A fresh install is never below the upgrade floor.
- R-CMWTJ: Updating the software preserves user data.
- R-19ZMS: Updating while Farhelm runs is supported on the Mac: the running app stays on its version, sessions keep
  running, and quit-and-reopen finishes the update.
- R-DGQCS: An update of an installation already in this layout, stopped at any point, leaves an app that launches either
  the old or the new version.
- R-MC7MN: Installing a release older than the installer's handoff floor runs that release's own published installer,
  with the protections it had then.
- R-755GB: Pre-handoff-floor installers do not protect an unrelated app at ~/Applications/Farhelm.app while they build
  its replacement (accepted).
- R-KDMAC: Defects in installers older than the handoff floor (0.31.1), or in state they or dev builds left, are not
  addressed unless highly catastrophic and not a very rare edge case (accepted).

**What uninstall removes and keeps**

- R-6VBM2: `farhelm uninstall` removes the selected local standalone installation for the current user: on the Mac the
  app (all kept versions) and terminal link; on Linux an earlier installer's install.
- R-KS4PZ: Beyond R-6VBM2, the macOS app bundle uninstall removes, with its terminal link, is the recognized
  installer-created one, and on Linux what it removes is the installed CLI.
- R-CW4MZ: Uninstall identifies the installation being removed rather than assuming files in the default directory are
  the targets.
- R-K6457: Ambiguous ownership or an unsupported installation produces an actionable refusal before any change. On
  Linux, manual removal advice tells the user to delete only the invoked `farhelm` program outright. Explain any
  previous copy and advise deleting items beside the program only if they belong to this installation and no install or
  update is running (detail).
- R-6G602: Uninstall stops, disables and removes no systemd user service, including units the removed
  `farhelm helm setup` wrote, and examines no processes on Linux; docs say how to remove the units by hand.
- R-S2GM6: Uninstall retains persistent user data and the hook files Farhelm set up for Grok and Antigravity (list in
  detail), reports known retained data folders (including none, exclusions and preview wording in detail), explains
  without looking for them that hidden `.farhelm-spares` folders may remain in checkout folders and can be deleted by
  hand after uninstalling, names discovered hook files (real directories only for hook folders) with deletion
  instructions, all in both preview and completion (gap in detail), and never presents itself as erasing all traces.
- R-YRHPX: There is no `--purge` in this first version of uninstall (accepted).
- R-E9EEE: Uninstall leaves project directories, agent harness installations and data, independent dependencies and
  unrelated files untouched, and never removes or re-permissions shared parent directories.
- R-H54G9: Uninstall affects only the selected local installation: it contacts no registered host, uninstalls no remote
  supervisor, and leaves a provisioning-owned local install alone.
- R-Q91RA: Removing a helm does not stop sessions on its remote hosts.
- R-VM2M8: Users of macOS releases without uninstall may need to upgrade once before using it; the current installer
  cannot supply that upgrade on Linux (accepted).
- R-ZDFYV: Supporting older binaries directly, or a separately downloaded uninstaller, is not required initially
  (accepted).

**How uninstall asks**

- R-P7V02: Uninstall shows the files it will remove and the data it will keep, then asks for confirmation; `--yes` skips
  only the confirmation, not ownership checks.
- R-BGJN6: Without an interactive confirmation channel, uninstall requires `--yes` rather than proceeding implicitly.
- R-FTED3: `--dry-run` reports proposed actions (including the supervisor stop) and blockers without changing files or
  stopping processes; blockers are ownership, recognition and ambiguity refusals only.
- R-N455F: The preview warns that an install or upgrade running now makes uninstall refuse; the real run refuses with a
  clear message for any held lock.

**What the user does first, and what uninstall reads**

- R-3A4GF: Before uninstalling, the user must stop local sessions and their terminals, quit the desktop app, and stop
  manually started Farhelm processes (an operator prerequisite).
- R-GJHVE: A one-time stop/restart when upgrading to the first uninstall-capable release is acceptable.
- R-FTFT2: Basic uninstall works on files only: no process walking, socket discovery, session-ownership reconstruction
  or runtime registry (one macOS supervisor-stop exception in detail).
- R-ZN3W4: On macOS, uninstall stops the supervisor the desktop app started, if it is still running.
- R-NJQCK: Uninstall stops only the exact process the app recorded starting, running a program inside the app being
  removed; any other supervisor is never stopped and refuses with a message to stop it.
- R-NNPAG: The supervisor stop is its orderly one, never a kill; a supervisor that does not exit within a bounded wait
  makes uninstall refuse with nothing removed.
- R-VXAVN: The supervisor stop happens only after confirmation, and after ruling out an open app that uses one of the
  two data folders uninstall knows (another app is noticed after the stop at the earliest, in detail); `--dry-run` lists
  it without doing it.
- R-KRH2Q: On macOS uninstall also reads locks: the supervisor's and helm's state-directory locks, and per-version locks
  inside the app.
- R-697Z8: A version in use refuses uninstall with nothing removed, naming the version and an `lsof` command (only the
  path when it cannot be quoted safely). Report the held lock and explain that the list shows possible blockers and can
  include programs keeping sessions alive. A match alone is no reason to quit one.
- R-6W247: On a volume where the locks cannot be taken, uninstall refuses and says how to remove Farhelm by hand.
- R-99RQA: Every Mac refusal that tells the user to remove Farhelm by hand first says that Farhelm's background service
  keeps running after the app quits, and to restart the Mac with reopening windows turned off and not open Farhelm again
  until removal is finished. Whenever a refusal gives these steps, including the installer's manual fallback for an old
  installation or a missing or unreadable installed version, it tells the user to check after rebooting that the app at
  the named path is the one they intend to remove and otherwise leave it alone. Lock refusals that give these steps also
  say to remove the Terminal command only if it belongs to this installation and to keep other links and wrappers.
- R-81WC2: Uninstall neither forcibly terminates agents nor claims all processes stopped, and explains the stopping
  prerequisite before removal, even with `--yes`.

**Diagnostics and ownership checks**

- R-PN6JS: Uninstall refusals name the actual filesystem check, the path, and the observed result or concrete error.
- R-2MJM0: A file's existence is never described as proof that a process is running.
- R-B3FPQ: Uninstall diagnostics appear in ordinary output without verbose mode, with enough evidence to investigate a
  suspected false positive.
- R-BEPD8: Ownership checks precede removal: nothing is deleted just because its name matches an expected artifact, and
  symlinks never redirect removal into unrelated files.
- R-RG8MT: Missing artifacts are acceptable to uninstall when the remaining installation can still be identified safely.

**Partial failure**

- R-JXXEX: A partway uninstall failure returns nonzero, distinguishes completed actions from remaining work, and
  explains how to retry.
- R-G5RC2: Completed removal steps need not be rolled back, but a retry tolerates them and continues cleanup safely.
- R-YFVCG: On macOS the app records that an uninstall is under way before removing anything; an interrupted uninstall
  then blocks updates, pauses the updater, and is finished by rerunning uninstall.
- R-WHK6T: The CLI stays available until the other required removal steps succeed, so an ordinary partial failure keeps
  the retry command (macOS accepted gap: R-V27QE).
- R-9GWFY: A successful uninstall does not promise that the removed command remains invocable.

**Overlapping and interrupted runs**

- R-JWE42: The installer and `farhelm uninstall` always leave a correct, defined state when interrupted at any point or
  when two runs overlap (including uninstall vs desktop startup or session creation).
- R-T36TS: A correct install/uninstall state is: completed; refused or failed before any change; or stopped partway such
  that the named command (usually a rerun) finishes or restores.
- R-GP4WH: Refusing is always acceptable, including refusing a second run while another holds the installation and
  refusing until the user runs the recovery command.
- R-0SAFR: Install/uninstall never deletes or replaces files it does not own, reports results that did not happen,
  leaves binaries/bundle/records disagreeing, or leaves unrecoverable state (exception: R-1Y4MZ's repairable state
  between two atomic writes).
- R-1Y4MZ: A run killed between two adjacent atomic writes may leave state that rerunning the same command repairs; that
  is accepted, even if the state is otherwise a wrong outcome.
- R-FZMJ6: Install/uninstall correctness is reached with the simplest mechanism that works, preferring a refusal over
  machinery that tries to carry on.
- R-9F8JR: Uninstall overlapping installation, updates, desktop startup or session creation must end correctly; refusing
  is acceptable.
- R-4MCFN: After confirmation, uninstall takes the locks those operations use and re-checks its plan; a held lock or a
  changed plan refuses with nothing removed (lock list in detail).
- R-GNVT1: Uninstall waits a few seconds only for the installation lock; the other locks are taken without waiting.
- R-0J7PF: An install or update that starts while uninstall holds the locks refuses in its own way.
- R-1FC7C: Another local account that can open `~/Applications` can hold the installation lock and so block the user's
  installs, updates and uninstall until it lets go (accepted).

**The install and uninstall document**

- R-GD5AH: `docs/install_uninstall.md` documents the current install, update and uninstall process in user-facing terms,
  and any change to that behavior updates it in the same change.
- R-C7RX7: The install/uninstall document assumes filesystem, macOS and Linux literacy, minimizes implementation detail,
  and covers a fixed list of topics (list in detail).
- R-8VVRD: The document names each installation ownership record by exact path and contents before using "ownership
  checks", and separates operator prerequisites from enforced checks.
- R-PWT2K: Installation instructions link to documentation of the removal procedure and its safety guarantees; the docs
  website's uninstall pages serve.

**Acceptance coverage**

- R-PNPEE: On macOS, automated tests exercise the real installer and installed uninstall through fresh install and
  update then removal, covering a fixed scenario list (list in detail).
- R-6BRNM: Filesystem-refusal tests verify the diagnostic's evidence against the fixture that caused the refusal, not
  merely that output says "unsafe" or names an artifact.
- R-X1137: macOS file behavior is tested on a native macOS runner; a simulated macOS layout on Linux alone is
  insufficient (headless testing of bundle work is allowed).
- R-5XZ18: The focused native-macOS checks must pass before shipping uninstall support.
- R-N88T6: While the installer refuses Linux, there is no end-to-end acceptance coverage of installer-made Linux
  installations; Linux uninstall and its lower-level tests remain (accepted).
- R-6NCWT: Concurrent install/uninstall lifecycle operations are outside the initial acceptance-test scope (accepted).

## Rules

### R-RXPZT: Mac on Apple silicon only, for now

The standalone installer temporarily supports only a Mac installing the desktop app, on Apple silicon, including when
run under Rosetta. Intel Macs and other operating systems are refused before any download or filesystem change.

enforced_by: test:scripts/test-install-sh.sh::Linux refuses with exit 1, test:scripts/test-install-sh.sh::Linux never
downloads, test:scripts/test-install-sh.sh::F12: a genuine Intel Mac (no arm64 hardware sysctl) is still rejected,
test:scripts/test-install-sh.sh::F12: Rosetta-shaped Darwin/x86_64 with arm64 hardware installs

### R-EBW48: Only the installer is limited

Beyond R-AK428: Linux remains supported for session hosts, which the helm provisions over SSH itself (the
hosts-provisioning part).

enforced_by: review

### R-AK428: The desktop app runs its own helm on Linux

enforced_by: review

### R-BC7FK: What the installer supplies on a Mac

enforced_by: review

### R-8QWNH: No Linux installer or updates for the desktop app

Linux installation and updates for the desktop app are deferred beyond the GPUI migration.

enforced_by: test:scripts/test-install-sh.sh::Linux refuses with exit 1, review

### R-G90Z4: Linux desktop packaging is unspecified

The Linux desktop app is new, and how it is packaged is not specified yet (R-8QWNH is the current state).

Accepted: the maintainer decided on 2026-11-15 to defer Linux installation and updates for the desktop app beyond the
GPUI migration (R-8QWNH).

enforced_by: review

### R-EGY13: The installer does not cover the Linux desktop app

Beyond R-8QWNH: the limit is temporary and is the one R-RXPZT states.

Accepted: it is among the maintainer-confirmed decisions on supported host setup, and the maintainer decided on
2026-11-15 to defer Linux installation and updates for the desktop app beyond the GPUI migration (R-8QWNH).

enforced_by: review

### R-T564M: No package managers

enforced_by: review

### R-NW21E: No root

enforced_by: review

### R-5M9VZ: The Mac layout

`~/.local/bin/farhelm` exists for using `farhelm` from a terminal. There is no custom install directory.

On a fresh install or an update, tell the user to keep Farhelm in Applications in their home folder for updates. After
an older installer succeeds (R-MC7MN), explain that versions that can update themselves need this location.

enforced_by: test:scripts/test-install-sh.sh::fresh install: ~/.local/bin/farhelm is a symlink to the forwarder,
test:scripts/test-install-sh.sh::fresh install: no farhelm-desktop in the bin directory,
test:scripts/test-install-sh.sh::assert_closing_message_contract, test:scripts/test-install-sh.sh::hand-off (pinned):
qualifies the location advice, test:scripts/test-install-sh.sh::hand-off failure: no success report

### R-8C7DA: Releases refused before anything changes

Staging may create the executable directory, but installs nothing.

enforced_by: test:scripts/test-install-sh.sh::pre-layout release over an installation: every file is unchanged,
test:scripts/test-install-sh.sh::pre-icon release creates no bundle

### R-VERDV: No services

The desktop app manages its own helm and local supervisor.

enforced_by: test:scripts/test-install-sh.sh::systemctl/launchctl were never invoked

### R-1JJ7G: A discoverable removal path

enforced_by: test:scripts/test-install-sh.sh::F15: full-path uninstall command is printed, review

### R-3SHMM: The hand-run installer trusts get.farhelm.io

The installer, run by hand, intentionally trusts get.farhelm.io over TLS: it learns the latest stable release from
get.farhelm.io, downloads that release's `SHA256SUMS` from it and the release archives through it, over HTTPS only (no
plain-HTTP redirects), and checks archives against those checksums. It does not itself verify the release signature that
the helm checks when provisioning other hosts.

Why: a fresh machine has no pinned key or verifier to check the signature with.

enforced_by: test:scripts/test-install-sh.sh::checksum mismatch exits 1, test:scripts/test-install-sh.sh::G1: it fetched
the checksums of the tag /latest named, review

### R-B85A8: The first download rests on TLS

Beyond R-3SHMM: a hand-run `scripts/install.sh` on a fresh machine has nothing to pin a key in. The signature guards
what a running helm provisions onto other hosts and what an installed app updates to (the app-updates part), not the
first download of Farhelm itself.

Accepted: the hand-run installer trusts get.farhelm.io over TLS intentionally (R-3SHMM), because a fresh machine has no
pinned key or verifier to check the signature with.

enforced_by: review

### R-ZEF7X: Only published releases

A release get.farhelm.io does not publish is refused, with no fallback to another source. Releases from before
get.farhelm.io existed are not published there, so the installer cannot install them.

enforced_by: test:scripts/test-install-sh.sh::404 says the release is not published on the origin,
test:scripts/test-install-sh.sh::404 exits 1

### R-63H9W: No release mirror

A value still exported in a shell must never redirect an install.

Why: a mirror that is safe for a download that verifies signatures would not be safe for one that does not.

enforced_by: test:scripts/test-install-sh.sh::M2 (helm mirror variable set): no request goes to that mirror,
test:scripts/test-install-sh.sh::M2 (helm mirror variable set): the download goes to get.farhelm.io over HTTPS

### R-S8460: A matching name is not ownership

Installation follows the same ownership rule as removal (R-BEPD8). The names the installer reserves for its own
temporary files are its to replace (R-EFR1A), and installing a release below the handoff floor runs that release's
installer with the protections it had then (R-MC7MN, R-755GB).

enforced_by: test:scripts/test-install-sh.sh::foreign Farhelm.app: the user's bundle is untouched,
test:scripts/test-install-sh.sh::K4: the user's farhelm-desktop is untouched

### R-7E97J: What the installer may change

The installer changes `Farhelm.app` only when it can show it built it. It replaces copies of `farhelm` and
`farhelm-desktop` that an earlier layout put in `~/.local/bin` only when their checksums match what that layout's
ownership record says it put there. Installing a release below the handoff floor runs that release's installer, which
does not protect an unrelated app at `~/Applications/Farhelm.app` (R-MC7MN, R-755GB).

enforced_by: test:scripts/test-install-sh.sh::foreign Farhelm.app: refused, test:scripts/test-install-sh.sh::K3: the
edited file is kept,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::a_foreign_app_and_a_vouched_legacy_app_are_both_preserved

### R-YJSNC: Anything else at the link's name is kept

Anything else at `~/.local/bin/farhelm`, whether the user's own file or a Farhelm from before the ownership record
existed, is kept under a visible name and reported, and the install proceeds. No crash or interruption point may lose
it.

enforced_by: test:scripts/test-install-sh.sh::K1: the kept copy is the user's file byte-for-byte,
test:scripts/test-install-sh.sh::K5: the kept copy keeps its bytes,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::a_late_terminal_command_is_kept_and_the_refusal_retains_preservation_notes,
review

### R-EFR1A: The whole bundle is the installer's

"Built it" covers the whole bundle. Once the installer recognizes `Farhelm.app` as one it made, everything inside it is
the installer's to replace or remove, old version folders included. The same holds for the names the installer reserves
for its own temporary files: `.farhelm-new.*` inside the app, and `.farhelm-link.<pid>` beside the Terminal link (only
older installers wrote that one; the current installer creates the link directly).

Accepted gap: anything a user puts inside a recognized `Farhelm.app` may be replaced or removed by the installer. The
product spec decides this outright: "built it" covers the whole bundle, along with anything a user put in it.

enforced_by:
test:crates/farhelm-supervisor/src/installation/dirs.rs::cleanup_removes_only_installer_temporaries_and_stays_inside_the_tree,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::updates_keep_the_id_and_prune_by_todays_rule

### R-B23K1: The whole-bundle rule changes nothing else

enforced_by: test:scripts/test-install-sh.sh::repair: a symlink with a staging-like name is not the installer's and
stays, review

### R-B2P89: Re-running the installer updates

The upgrade floor is in the durability-and-upgrades part.

enforced_by: test:scripts/test-install-sh.sh::G1: the installed version is the one /latest named,
test:scripts/test-install-sh.sh::new-release update exits 0, test:scripts/test-install-sh.sh::bare X.Y.Z (no leading v)
installs

### R-DPG2Z: Below the floor

An older installation, below the upgrade floor, is refused before the update starts. The refusal's path forward is: stop
local sessions and their terminals, quit Farhelm, run `farhelm uninstall`, then run the installer. Uninstall keeps the
data on disk, but whether the new release can use it is decided per feature.

enforced_by: test:scripts/test-install-sh.sh::old layout: the remedy uninstalls first,
test:scripts/test-install-sh.sh::old layout: app and command copies are untouched,
test:scripts/test-uninstall.py::test_old_layout_update_refuses_without_changing_the_installation

### R-WEQJZ: Releases without uninstall

The installation documentation must describe how to remove the app and installed command files by hand.

enforced_by: test:scripts/test-install-sh.sh::recordless legacy bundle: manual fallback when uninstall cannot run,
review

### R-E48FV: A fresh install is never below the floor

enforced_by: review

### R-CMWTJ: Updates keep user data

enforced_by: review

### R-19ZMS: Updating while Farhelm runs

The running Farhelm keeps working on the version it started with: its sessions keep running, new sessions start, and
agents' `farhelm` commands and conversation tracking keep working. Quitting and reopening Farhelm finishes the update,
after which sessions started before it use the new version too.

enforced_by: test:scripts/test-install-sh.sh::new-release update: a session of the running 1.2.3 still reaches 1.2.3,
test:scripts/test-install-sh.sh::new-release update keeps the old version beside the new, review

### R-DGQCS: An interrupted update still launches

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_stopped_after_each_step_starts_and_a_rerun_finishes_it,
test:scripts/test-install-sh.sh::SIGTERM mid-run: no leftover staging directory

### R-MC7MN: Older releases install with their own installer

enforced_by: test:scripts/test-install-sh.sh::hand-off (pinned): says the older release's own installer runs,
test:scripts/test-install-sh.sh::hand-off (tampered installer): refuses

### R-755GB: Older installers do not protect an unrelated app

Installers of releases below the handoff floor do not protect an unrelated app put at `~/Applications/Farhelm.app` while
they build its replacement.

Accepted: installing such a release runs that release's own published installer, with the protections it had then
(R-MC7MN), and defects in those installers are not addressed short of R-KDMAC's bar.

enforced_by: review

### R-KDMAC: Defects of older installers

This covers the installers of releases older than the handoff floor (0.31.1) and state those installers or development
builds left behind.

Accepted: the product spec decides that such defects are not addressed unless the problem is highly catastrophic and not
a very rare edge case.

enforced_by: review

### R-6VBM2: What uninstall removes

On Linux it removes an installation an earlier installer made, in the default installation directory or a custom one.

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove,
test:crates/farhelm/src/uninstall/ownership.rs::successful_linux_plan_and_retained_desktop_are_distinct

### R-KS4PZ: The artifacts removed

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove,
test:crates/farhelm/src/uninstall/app.rs::the_link_is_removed_only_while_it_points_at_the_forwarder

### R-CW4MZ: Identify, do not assume

enforced_by: test:crates/farhelm/src/uninstall/ownership.rs::executable_alias_selects_the_real_flat_installation,
test:scripts/test-uninstall.py::test_cli_outside_the_app_names_the_installed_command

### R-K6457: Refuse before changing

On standalone Linux, tell the user to stop Farhelm and delete only the invoked `farhelm` program outright. Name
`.farhelm-installation`, `.farhelm-install.lock` and `.farhelm.old` when present. Explain that an interrupted update can
leave a previous copy of the program at `.farhelm.old`. Tell the user to delete each neighbor only if it belongs to this
installation and no install or update is running, leaving unrelated files and folders alone.

enforced_by: test:scripts/test-uninstall.py::test_foreign_bundle_entry_refuses,
test:crates/farhelm/src/uninstall/ownership.rs::mismatched_flat_digest_refuses,
test:crates/farhelm/src/uninstall/ownership.rs::manual_removal_qualifies_a_lone_lock,
test:crates/farhelm/src/uninstall/ownership.rs::a_backup_directory_is_not_assumed_to_belong_to_farhelm,
test:crates/farhelm/src/uninstall/locks.rs::an_interrupted_installers_lock_names_the_by_hand_removal,
test:crates/farhelm/src/uninstall/ownership.rs::malformed_truncated_and_oversized_records_refuse

### R-6G602: No systemd units, no processes on Linux

That includes the units `farhelm helm setup` wrote on a Linux machine before that command was removed: uninstall leaves
them in place, and the installation documentation says how to remove them by hand. On Linux uninstall examines no
processes; the user stops any service that runs Farhelm, which stays an operator prerequisite (R-3A4GF).

enforced_by: review

### R-S2GM6: What uninstall keeps

Persistent user data is retained, including session history, attachments, credentials, the host registry, preferences,
logs, cached payloads, repository caches, and prepared checkouts inside the configured checkout roots. Retaining data
must not be presented as erasing all traces of Farhelm.

The preview and completion name the data folders uninstall knows, the one the shell selects and the default one, that
exist when it makes its plan. When neither exists, it says so. Checkout folders are not named, and the preview says that
other custom locations are untouched. Both the preview and completion say that, if managed checkouts were used, hidden
`.farhelm-spares` folders inside checkout folders stay too and can be deleted by hand after uninstalling. Uninstall does
not look for them.

The hook files Farhelm set up for Grok and Antigravity (R-HR0F4) also stay. When uninstall finds them, the preview and
completion name them and say how to delete them. It looks in their standard places and, for Grok, under the `GROK_HOME`
of the shell it runs in. Uninstall names a hook folder such as Antigravity's plugin folder only when the path is a real
directory. It skips files and symbolic links at that path.

Accepted gap: a Grok hook file that the supervisor set up under a different `GROK_HOME` is not found or named.

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove,
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::uninstall_only_names_real_hook_folders,
test:crates/farhelm/src/uninstall.rs::the_kept_data_folders_that_exist_are_named_before_and_after,
test:crates/farhelm/src/uninstall.rs::the_hooks_farhelm_set_up_for_agents_are_named_before_and_after, review

### R-YRHPX: No purge

Accepted: the product spec scopes `--purge` out of this first version of uninstall; persistent user data is retained
(R-S2GM6).

enforced_by: review

### R-E9EEE: What uninstall leaves untouched

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove,
test:scripts/test-uninstall.py::test_remove_through_an_indirect_terminal_link, review

### R-H54G9: Local only

Remotely provisioned supervisors are uninstalled from the Hosts panel (the hosts-provisioning part).

enforced_by: review

### R-Q91RA: Remote sessions keep running

That is, uninstalling the local installation does not stop sessions on the helm's remote hosts.

enforced_by: review

### R-VM2M8: Releases without uninstall

Accepted: supporting those older binaries directly, or a separately downloaded uninstaller, is not required initially
(R-ZDFYV).

enforced_by: review

### R-ZDFYV: No support for pre-uninstall binaries

Accepted: the product spec states this as not required initially.

enforced_by: review

### R-P7V02: Show, then confirm

enforced_by: test:scripts/test-uninstall.py::test_confirmation,
test:scripts/test-uninstall.py::test_fresh_preview_and_remove

### R-BGJN6: No implicit yes

enforced_by: test:scripts/test-uninstall.py::test_confirmation

### R-FTED3: The dry run

`--dry-run` reports the proposed actions, including stopping the desktop app's own supervisor (R-ZN3W4), and any
blockers, without changing files or stopping processes. Those blockers are ownership, recognition and ambiguity
refusals, not predictions about locks held at preview time, such as an open desktop app or a running installer.

enforced_by: test:scripts/test-uninstall.py::test_fresh_preview_and_remove,
test:crates/farhelm/src/uninstall.rs::a_dry_run_names_the_stop_and_stops_nothing

### R-N455F: The preview warns about a running install

enforced_by: test:scripts/test-uninstall.py::test_app_lock_interplay, review

### R-3A4GF: Stop everything first

Quitting the app or the supervisor alone is not enough. This is an operator prerequisite, not a check the command
enforces.

Why: sessions may survive a supervisor exit.

enforced_by: review

### R-GJHVE: One stop and restart is acceptable

enforced_by: review

### R-FTFT2: Files only

Basic uninstall operates on files. It does not walk processes, discover runtime sockets, reconstruct session ownership,
or introduce a runtime registry. The one deliberate exception is the macOS stop of the desktop app's own supervisor
(R-ZN3W4); the other runtime facts it reads on macOS are locks (R-KRH2Q).

enforced_by: review

### R-ZN3W4: The app's own supervisor is stopped

Why: the app's supervisor keeps running after the app quits and would otherwise make the uninstall refuse until the user
found a process they never started themselves.

enforced_by: test:crates/farhelm/src/uninstall.rs::the_apps_own_supervisor_is_stopped_and_the_uninstall_proceeds

### R-NJQCK: Only that exact supervisor

It stops only the process the app recorded starting, after checking that the live process is exactly that one and that
it runs a program inside the app being removed. A supervisor started any other way is never stopped and refuses as
before, with a message saying to stop it.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_supervisor_the_app_did_not_start_is_not_stopped,
test:crates/farhelm/src/uninstall.rs::a_record_replaced_after_confirmation_is_not_acted_on

### R-NNPAG: An orderly stop with a bounded wait

enforced_by: test:crates/farhelm/src/uninstall.rs::a_supervisor_that_does_not_stop_refuses_with_nothing_removed

### R-VXAVN: When the stop happens

The two folders are the default one and the one the shell selects. An uninstall that finds an app open on either stops
nothing.

Accepted gap: an app opened with another data folder, or one that is only just starting, is not noticed before the
supervisor stop. If it holds the version of Farhelm it runs (R-NZQBG says when it does), uninstall notices it then,
refuses and removes nothing. If it had stopped a supervisor, it says so and says that opening Farhelm starts it again
(R-TN1R7). This does not cover an app that holds no such lock.

Why that is accepted: the message says what happened, no session ends, and opening Farhelm recovers.

On macOS, quit the installed app before uninstalling if you run it with `FARHELM_DESKTOP_FARHELM` and a data folder
outside those two. The override takes no app version lock (R-NZQBG). If nothing else holds the version, uninstall can
remove the open app. This limit is accepted because only a developer overriding both defaults needs to account for it.

enforced_by: test:crates/farhelm/src/uninstall.rs::an_open_app_refuses_before_its_supervisor_is_stopped,
test:crates/farhelm/src/uninstall.rs::a_plan_that_changed_after_confirmation_stops_nothing,
test:crates/farhelm/src/uninstall.rs::a_dry_run_names_the_stop_and_stops_nothing,
test:crates/farhelm/src/uninstall.rs::a_refusal_after_the_stop_says_the_supervisor_was_stopped

### R-KRH2Q: The locks uninstall reads

The other runtime facts uninstall reads on macOS are locks: whether the supervisor's and helm's state-directory locks
are held, and whether any version of Farhelm kept in the app is locked by a program still running it.

Why: to keep an open desktop app from running against an installation being removed.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_held_supervisor_lock_refuses_without_removing,
test:crates/farhelm/src/uninstall.rs::a_version_in_use_refuses_naming_it_and_removes_nothing

### R-697Z8: A version in use

The refusal names the version and gives a pasteable `lsof` command on its program. It warns against quitting programs
just because they appear in the list. A path that is not UTF-8 or holds a control character is named without a command.
The lock alone cannot identify the program holding it.

Why: a lock says only that something holds it, not what, and it need not be Farhelm.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_version_in_use_refuses_naming_it_and_removes_nothing

### R-6W247: No locks, no uninstall

Why: without the locks it cannot tell what still uses a version.

enforced_by: review

### R-99RQA: Restart before removing the Mac app by hand

This covers the below-floor manual fallback (R-DPG2Z, R-WEQJZ, R-JY5EJ), uninstall where the installation or one of its
versions cannot be locked (R-6W247, R-PPCBS), and the installer on a volume that cannot be locked. The step comes before
the instruction to remove the app, because the local supervisor outlives the app (R-QG9WJ), and matches
`docs/install_uninstall.md` (R-GD5AH). The report of an uninstall that failed partway doesn't carry the step. That
uninstall had already stopped the app's supervisor and locked every version (R-ZN3W4, R-NJQCK, R-697Z8). Someone whose
ordinary `farhelm uninstall` works does not need it.

The installer can fail to lock before checking ownership. Uninstall can fail before rechecking the app path from the
preview. Even when the installer checked ownership before refusing an update, another app can take the same path during
the restart. Both the manual fallback for that refusal and the lock refusals tell the user to verify the app after
rebooting and leave it alone unless it is the Farhelm app they meant to remove.

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_below_the_floor_preserves_the_existing_installation,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::unknown_installation_records_refuse_and_expectations_still_run_first,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_unsupported_volume_refusal_puts_the_restart_before_deletion,
test:crates/farhelm/src/uninstall/locks.rs::an_unsupported_installation_lock_requires_restart_before_deletion,
test:crates/farhelm/src/uninstall.rs::a_refusal_keeps_its_causes_and_one_period_before_the_note

### R-81WC2: No force, no false proof

enforced_by: review

### R-PN6JS: Refusals say what was checked

enforced_by: test:crates/farhelm/src/uninstall/ownership.rs::raw_path_bytes_are_escaped_and_inspection_is_read_only,
review

### R-2MJM0: Existence is not proof

enforced_by: review

### R-B3FPQ: Diagnostics without verbose mode

enforced_by: review

### R-BEPD8: Ownership before removal

A foreign file or bundle must not be deleted merely because its name matches an expected artifact, and symlinks must not
redirect removal into unrelated files or directories.

enforced_by: test:scripts/test-uninstall.py::test_foreign_record_link_refuses,
test:scripts/test-uninstall.py::test_foreign_bundle_entry_refuses,
test:crates/farhelm/src/uninstall/app.rs::a_symlinked_payload_refuses

### R-RG8MT: Missing artifacts

enforced_by: test:scripts/test-uninstall.py::test_missing_payload_is_retryable,
test:crates/farhelm/src/uninstall/app.rs::missing_payloads_from_an_earlier_attempt_are_completed_work

### R-JXXEX: A partway failure

enforced_by: test:crates/farhelm/src/uninstall/removal.rs::every_failure_before_the_retry_command_is_retryable, review

### R-G5RC2: No rollback, a tolerant retry

enforced_by: test:scripts/test-uninstall.py::test_missing_payload_is_retryable

### R-YFVCG: An interrupted uninstall stays recognizable

On macOS the app records that an uninstall is under way before anything is removed, so an interrupted uninstall stays
recognizable: an update refuses to finish into it, the app's updater pauses and says to run uninstall again, and
rerunning uninstall finishes it.

enforced_by: test:crates/farhelm/src/uninstall.rs::an_interrupted_uninstall_records_removing_first_and_a_retry_finishes,
test:crates/farhelm-desktop/src/updater.rs::an_interrupted_installation_pauses_updates_with_a_notice

### R-WHK6T: The retry command stays

The CLI remains available until the other required removal steps succeed, so an ordinary partial failure does not remove
the user's retry command. On macOS a failure after the retry command's own pieces start going can leave no runnable CLI
(R-V27QE).

enforced_by: test:crates/farhelm/src/uninstall/removal.rs::every_failure_before_the_retry_command_is_retryable,
test:crates/farhelm/src/uninstall/app.rs::the_installed_app_is_planned_with_the_retry_command_last

### R-9GWFY: After success the command may be gone

enforced_by: review

### R-JWE42: Always a correct state

This covers a run interrupted at any point (Ctrl-C, a closed terminal, a crash, a reboot) and two runs of these commands
overlapping, including uninstall overlapping desktop startup or session creation.

enforced_by: test:scripts/test-uninstall.py::test_app_lock_interplay,
test:crates/farhelm-supervisor/src/installation/install/tests.rs::an_update_stopped_after_each_step_starts_and_a_rerun_finishes_it,
review

### R-T36TS: What a correct state is

A correct state is one of these: the run completed; the run refused or failed before changing anything; or the run
stopped partway and the command its message names, normally the same command run again, either finishes the job or
restores the previous installation.

enforced_by: review

### R-GP4WH: Refusing is acceptable

enforced_by: review

### R-0SAFR: What is never acceptable

Doing the wrong thing is not acceptable: deleting or replacing a file the command does not own; reporting a result that
did not happen; leaving binaries, the macOS app bundle and their ownership records disagreeing with each other; or
leaving a state that no documented command recovers from.

Exception: R-1Y4MZ's state between two adjacent atomic writes, which rerunning the same command repairs.

enforced_by: review

### R-1Y4MZ: Between two atomic writes

Such a state is an accepted stopped-partway state, with rerunning the same command as the expected recovery, even if the
intermediate state is one of the wrong outcomes R-0SAFR lists.

enforced_by: test:scripts/test-install-sh.sh::repair: a killed run's half-copied files are gone, review

### R-FZMJ6: The simplest mechanism

enforced_by: review

### R-9F8JR: Uninstall overlapping other operations

Like any other overlap, this falls under R-JWE42: the outcome must be correct, and refusing is acceptable.

enforced_by: test:scripts/test-uninstall.py::test_app_lock_interplay, review

### R-4MCFN: Locks after confirmation

After confirmation, uninstall takes the locks those operations already use and then re-checks what it is about to remove
under them: on macOS the installer's installation lock on `~/Applications` together with the lock folder older
installers use, and the supervisor's and helm's state-directory locks (R-PPCBS and R-VNP95 have the details); on Linux
the installer's install-directory lock. A lock already held, or a plan that changed since confirmation (including a
different app put at the same place), refuses with nothing removed.

enforced_by: test:crates/farhelm/src/uninstall.rs::a_held_install_lock_refuses_without_removing,
test:crates/farhelm/src/uninstall.rs::a_plan_that_changed_after_confirmation_refuses_without_removing,
test:crates/farhelm/src/uninstall.rs::an_app_swapped_in_after_confirmation_refuses_without_removing

### R-GNVT1: Only the installation lock is waited for

enforced_by:
test:crates/farhelm/src/uninstall/locks.rs::install_lock_matches_the_installers_shape_and_refuses_when_held, review

### R-0J7PF: Install and update refuse while uninstall holds the locks

enforced_by: test:scripts/test-uninstall.py::test_app_lock_interplay

### R-1FC7C: Another account can hold the installation lock

The installation lock is taken on `~/Applications` itself (R-B7QRR), and any process that can open that folder for
reading can take the same lock, as can one that can open a fallback lock file an older release created there. While a
program of another local account holds it, the installer waits its few seconds and then says another install or
uninstall is running, `farhelm uninstall` refuses the same way, and the app's automatic update check finds the lock busy
and retries every minute without a notice for as long as it is held (R-ZM85R); a user's check says why it did nothing.
Nothing is lost or exposed: the worst case is a blocked or stalled update. Keeping `~/Applications` closed to other
accounts is the user's responsibility, as keeping install directories unwritable by them is (R-ZATXP).

The desktop installer is built primarily for single-user machines. That never excuses leaving out a security-critical
property, but an edge case like this one, which costs availability only, is accepted.

Why: the desktop installer primarily targets single-user machines, and this edge case costs availability only.

enforced_by: review

### R-GD5AH: The document stays current

`docs/install_uninstall.md` must document the current installation, update and uninstall process in user-facing terms
and stay accurate as that behavior changes. A change to those user-visible behaviors updates the document in the same
change.

enforced_by: review

### R-C7RX7: What the document covers

The document assumes readers understand filesystems, macOS and Linux, and minimizes implementation detail. It explains
the commands, installed and retained files, service behavior, operator prerequisites, ownership and deletion safeguards,
their limits, and how to handle refusals or partial removal.

enforced_by: review

### R-8VVRD: Ownership records by name

The document identifies each installation ownership record by its exact path and explains what it contains before
relying on the term "ownership checks". It distinguishes operator shutdown prerequisites from checks the command
actually enforces.

enforced_by: review

### R-PWT2K: Installation instructions lead to removal

Installation instructions link to documentation that lets users find both the removal procedure and its safety
guarantees. The user-facing installation instructions are the docs website's Install page
(`website/src/content/docs/docs/get-started/install.md`), and its links to the website's Uninstall and Update or
uninstall pages satisfy this rule; it need not link the repository's install/uninstall document.

enforced_by: review

### R-PNPEE: Native acceptance tests

On macOS, automated tests must exercise the actual installer and the installed uninstall command through fresh
installation and update, each followed by removal. They must verify paths containing spaces and quotes, dry-run and
confirmation behavior, retained data and unrelated files, foreign artifacts and symlinks, the stopping prerequisite, and
partial-failure retries.

enforced_by: check:scripts/test-uninstall.py, review

### R-6BRNM: Refusal tests check the evidence

An assertion that output merely says "unsafe" or names an artifact does not establish R-PN6JS.

enforced_by: review

### R-X1137: Native macOS runners

Bundle construction and removal can be tested headlessly, without rendering the UI.

enforced_by: check:scripts/test-uninstall.py, review

### R-5XZ18: A gate before shipping

These focused checks must pass before shipping uninstall support. Uninstall support has shipped; on-demand CI and the
release workflow run the native macOS harness.

enforced_by: check:scripts/test-uninstall.py, review

### R-N88T6: No Linux installer acceptance coverage

This does not remove Linux uninstall behavior or its lower-level tests.

enforced_by: review

### R-6NCWT: Concurrent runs are outside acceptance scope

enforced_by: review
