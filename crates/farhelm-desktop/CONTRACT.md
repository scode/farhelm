+++
summary = "The desktop app process: embedded helm, the local supervisor it starts or adopts, startup refusals, window frame, native glue."
depends = ["crates/farhelm-helm","crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-supervisor","crates/farhelm-supervisor/src/installation","crates/gui/farhelm-gui"]
wire_depends = ["crates/farhelm"]
implements = ["helm-connection","desktop-chrome-and-ui","durability-and-upgrades","install-local","session-creation","notifications-alerts","terminal-links","file-links","attachments","security","keyboard-focus","app-updates","notifications-notices"]
mixed = ["crates/farhelm-desktop/src","crates/farhelm-desktop/tests/fixtures/advisories","crates/farhelm-desktop/tests/fixtures/updater-release","crates/farhelm-desktop/tests/fixtures/updater-release/variants/no-installer","crates/farhelm-desktop/tests/fixtures/updater-release/variants/wrong-comment"]

[[owns]]
path = "crates/farhelm-desktop/src/agent.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/bundle.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/lib.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/local_host.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/login_path.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/main.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/second_launch.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/sound.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/state.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/tab_reach.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/time_zone.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[owns]]
path = "crates/farhelm-desktop/src/window_state.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "one rule per reviewable promise, most with a short detail or only enforced_by, so honest summary lines exceed 31% of the file"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "about 36 one-line rules (startup, supervisor replacement, window frame) whose details are short; the summary runs well over 32%"
+++

# The desktop app process: contract

`crates/farhelm-desktop` is the desktop app's process: the bootstrap that embeds the helm and starts or finds the local
supervisor, the pre-window refusal surface, the updater (its own module, `crates/farhelm-desktop/src/updater`) and the
app's state files, built as a library the GUI is wired into, plus the `farhelm-desktop` binary. This file is what the
installer, uninstall, the supervisor the app starts, the scripts that launch the app and the release tests may rely on.
The user-facing promises are in the product parts this module implements; the bundle layout is
`SHARED/mac-bundle-layout.md`.

## Summary

**The local supervisor**

- R-V1563: The local supervisor is a separate process: the app reuses one that answers (unless it is the app's own
  outdated or wedged one) or starts it detached, and it outlives the app.
- R-SY6RS: Nothing stops the app's supervisor when the app quits, refuses at startup or panics.
- R-6DCDH: A reused (already running) supervisor keeps its existing environment, including the PATH it started with
  (known gap).
- R-QX8WX: The Mac app bundles no tmux, needs none, and hands its managed supervisor no tmux.
- R-S96Z9: The app decides about, stops and starts its supervisor only under helm-token.lock, taken before it reads its
  supervisor record; every writer and remover of that record, uninstall included, holds the same lock.
- R-XRXV5: `FARHELM_DESKTOP_REOPENED` is for the reopened app alone: it is removed from the environment of the
  supervisor the app starts (and so of every session) and of the next instance Restart to update opens.

**Versions inside Farhelm.app**

- R-KG9RG: In a bundle with `Contents/Versions/`, the app starts its supervisor from its own compiled version's folder
  and refuses, never falling back to the forwarder, if that is missing; `FARHELM_DESKTOP_FARHELM` overrides the choice.
- R-NZQBG: When the app chose `farhelm` from its own version folder, it holds that version's lock from before it probes
  for or spawns a supervisor until it exits; a program named by `FARHELM_DESKTOP_FARHELM` is never held.
- R-FAN2D: The app's version-lock descriptor is close-on-exec, so neither its supervisor nor the updater's installer
  inherits it.
- R-ZM3NP: A long-lived supervisor keeps its version's lock, so pruning keeps that version until the supervisor is
  replaced.
- R-GAM94: Startup refuses with one sentence when the app's own version is gone and the app does not reopen under
  R-QN65Y, or when that version is still held exclusively after five seconds (missing-version wording in R-HYEXX).
- R-HYEXX: A missing own version that does not reopen refuses with words chosen by the installation's record:
  uninstalled, an interrupted install, or the plain sentence that keeps the installer's release marker (cases in
  detail).

**Startup output and inputs**

- R-8A7GJ: Every pre-window desktop refusal prints one `farhelm-desktop: ...` stderr line and exits 1; on macOS it also
  goes to Console and a critical alert.
- R-9ZXFW: The app fills the embedded helm's `HelmArgs`: the payload directory from `FARHELM_HELM_PAYLOAD_DIR`, the
  ensure-hosts file in agent builds only, and the devbuild flag from `FARHELM_DESKTOP_DEVBUILD=1`, which only
  `scripts/devbuild-mac.sh` sets.
- R-RAW9Z: `desktop.sock` (mode 0600) is the Linux app's second-launch socket, present only while the app runs; a second
  launch hands its activation token through it and exits.
- R-PZE0Q: The standing brick-test filename announcements-test.json in `FARHELM_ANNOUNCEMENTS_PATH` reserves the pending
  announcement batch for the bell in that process.

## Rules

### R-V1563: The local supervisor is its own process

Beyond R-QG9WJ (the app starts its local supervisor, which keeps running after the app quits): the app discovers a
supervisor that already answers and leaves it alone, unless it is the app's own outdated or wedged one (R-C6XH1);
otherwise it starts `farhelm supervisor run` detached (R-WEQAE).

enforced_by: test:src/lib.rs::the_app_replaces_only_its_own_supervisor_and_only_when_it_must, review

### R-SY6RS: Nothing stops the supervisor with the app

Beyond R-Y06B7 (the app's local supervisor runs detached and survives quitting the app), this holds for every way the
app ends: a quit, a startup refusal and a panic.

enforced_by: review

### R-6DCDH: A reused supervisor keeps its environment

Known gap: the new app launch's PATH handoff (R-FG4ZV) does not reach a supervisor that was already running.

enforced_by: review

### R-QX8WX: No tmux from the Mac app

enforced_by: review

### R-S96Z9: The launch lock

The whole decision about the local supervisor (R-C6XH1), and any stop or start, happens under the helm's
helm-token.lock. It is taken before the app's supervisor record (desktop-supervisor.json in the state directory) is read
or anything is discovered, waiting up to five seconds for a brief holder as the helm does, and released just before the
launch's own embedded helm takes it. So a launch beside an open app refuses without touching anything, and two launches
cannot act on what they saw before the other changed it.

enforced_by: test:src/lib.rs::the_launch_lock_refuses_beside_an_open_app_and_waits_out_a_brief_holder, review

### R-XRXV5: The reopen marker stays with one app

The marker is the one R-QN65Y sets on a reopen.

enforced_by: test:src/updater.rs::the_relaunch_command_removes_launch_only_settings, review

### R-KG9RG: Which `farhelm` the app starts

The app starts its managed supervisor from `Contents/Versions/<its own compiled version>/farhelm` when its bundle has a
`Contents/Versions/` folder, and refuses with an error naming the missing folder rather than falling back to its
sibling, which in that layout is the forwarder. `FARHELM_DESKTOP_FARHELM` still overrides the choice, and an app without
the folder still uses its sibling.

enforced_by: test:src/bundle.rs::the_versioned_layout_starts_this_apps_own_version,
test:src/bundle.rs::a_missing_version_folder_refuses_instead_of_using_the_forwarder,
test:src/bundle.rs::the_override_wins_in_the_versioned_layout_too,
test:src/bundle.rs::a_bundle_without_versions_still_uses_the_sibling

### R-NZQBG: The app holds its version

The app is not itself a program in a version folder, so it holds that version's lock on the `farhelm` it chose from its
own version folder. Holding it from before the first probe until exit covers the time before its supervisor exists and
every supervisor restart. A program named by `FARHELM_DESKTOP_FARHELM` is not held even inside a bundle.

enforced_by: test:src/bundle.rs::the_app_holds_its_supervisors_version,
test:src/bundle.rs::an_override_into_a_version_folder_is_not_held

### R-FAN2D: The version lock is not inherited

enforced_by: review

### R-ZM3NP: A running supervisor keeps its version

enforced_by: review

### R-GAM94: A gone or busy version refuses with one sentence

A version that is already gone, whether found missing or removed before the lock was taken, refuses startup with one
sentence saying to open Farhelm again, and so does one still held exclusively (by an update or uninstall) after the
five-second wait. For a version found missing in a bundle, R-QN65Y's reopen and R-HYEXX's record cases come first.

enforced_by: test:src/bundle.rs::a_missing_own_version_refuses_the_same_way_before_and_after_resolution, review

### R-HYEXX: The missing-version refusals

Beyond R-2GE82 (a missing own version reopens once on the same installation or refuses with one sentence): a record (the
installation's ownership record at the app's place) that is gone or says `removing` refuses with "Farhelm was
uninstalled" and the install command; one that says `installing` refuses with "an install was interrupted" and the
command that finishes it; anything else refuses with the plain missing-version sentence (R-GAM94). That plain sentence
keeps the marker text the installer looks for in a downloaded desktop program to recognize a release with the
side-by-side layout, so it changes only together with the installer's check.

enforced_by: test:src/bundle.rs::a_missing_own_version_reopens_only_into_the_same_installation_once,
test:src/bundle.rs::the_installers_release_marker_is_in_this_refusal

### R-8A7GJ: Pre-window refusals

The line is plain text. On macOS it also goes to Console and to a critical native alert.

Why: a Finder or Spotlight launch has no terminal, so it needs a visible diagnostic.

enforced_by: test:src/lib.rs::native_refusal_commands_escape_each_surface_exactly, review

### R-9ZXFW: What the app hands its embedded helm

These are `HelmArgs` fields; no command-line flag sets them. The devbuild flag is for a devbuild running on its own
state.

enforced_by: test:src/lib.rs::a_helm_started_with_an_ensure_hosts_file_lists_its_hosts, review

### R-RAW9Z: The second-launch socket

The socket is in the app's state directory. A second launch hands the app already open its activation token through it
and exits.

enforced_by: test:src/second_launch.rs::a_second_launch_hands_over_only_to_a_live_app_and_carries_its_token, review

### R-PZE0Q: The brick test's announcements are for the bell

Only the exact filename counts. With it the app tells the window (`announcements_from_bell`, the GUI's
`AnnouncementsFromBell`) that its start must not open the pending batch automatically, so the batch waits for the bell
even when the signed feed arrived before the first window. The release brick test
(`releasing/mac-vm-test/BRICK-TEST.md`) relies on this.

Why: the native brick-test check needs to open the batch from the bell even if the signed feed arrives before the first
window.

enforced_by:
test:crates/gui/farhelm-gui/src/welcome/tests.rs::the_brick_launch_reserves_an_already_pending_batch_for_the_bell,
review
