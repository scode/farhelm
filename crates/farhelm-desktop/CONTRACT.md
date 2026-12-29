+++
summary = "The desktop app process: embedded helm, the local supervisor it starts or adopts, startup refusals, window frame, native glue."
depends = ["crates/farhelm-helm","crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-supervisor","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/core/host_launch","crates/gui","crates/gui/farhelm-gui","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/voice"]
implements_rules = ["R-WYD8B","R-PPJJJ","R-EF4P7","R-2P4J5","R-MC1DX","R-6VHWT","R-3J7J9","R-HNJRC","R-X4HJ6","R-QPEP8","R-JWFRY","R-TC54G"]
wire_depends = ["crates/farhelm","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/provisioning","crates/farhelm-supervisor/src/service/sweep","packaging/installer"]
exports = ["crates/farhelm-desktop/src/updater"]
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
path = "crates/farhelm-desktop/src/voice.rs"
tag = "permanent"
reason = "the desktop app supplies the native microphone recorder"

[[owns]]
path = "crates/farhelm-desktop/src/window_state.rs"
tag = "permanent"
reason = "stays in crates/farhelm-desktop/src"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "36 rule summaries come to 6.6 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "three concerns of the app process (startup and refusals, replacing the local supervisor, the saved window frame) with their accepted gaps and the reasons nobody could reconstruct come to about 22 KB; splitting needs submodules for them"
+++

# The desktop app process: contract

`crates/farhelm-desktop` is the desktop app's process: the bootstrap that embeds the helm and starts or finds the local
supervisor, the pre-window refusal surface, the updater (its own module, `crates/farhelm-desktop/src/updater`) and the
app's state files, built as a library the GUI is wired into, plus the `farhelm-desktop` binary. This file is what the
installer, uninstall, the supervisor the app starts, the scripts that launch the app and the release tests may rely on.
The user-facing promises are in the product parts this module implements; the bundle layout is
`SHARED/mac-bundle-layout.md`.

## Summary

**Supervisor**

- R-V1563: Reuse an answering local supervisor (unless it is the app's own outdated/wedged one) or start one detached;
  it outlives the app.
- R-SY6RS: Nothing stops the app's supervisor on quit, startup refusal, or panic.
- R-6DCDH: A reused supervisor keeps its existing environment, including PATH (known gap).
- R-QX8WX: The Mac app bundles no tmux and hands its managed supervisor none.
- R-S96Z9: Decide about, stop, and start the supervisor under helm-token.lock before reading its record; every
  writer/remover (including uninstall) takes the same lock.
- R-XRXV5: Strip `FARHELM_DESKTOP_REOPENED` from the started supervisor's environment and any Restart-to-update child.
  Strip a Farhelm session's marker, token, socket and agent-reporter variables from the started supervisor's environment
  (a cheap safeguard for unsupported manual launches inside a Farhelm session, detail).

**Bundle versions**

- R-KG9RG: In a `Contents/Versions/` bundle, start the supervisor from the compiled version's folder (never falling back
  to the forwarder); `FARHELM_DESKTOP_FARHELM` overrides.
- R-NZQBG: Hold the version lock from before probing/spawning until exit when using the bundle's `farhelm`; never hold
  it for `FARHELM_DESKTOP_FARHELM`.
- R-FAN2D: Mark the version-lock descriptor close-on-exec so neither supervisor nor updater inherits it.
- R-ZM3NP: A long-lived supervisor keeps its version lock so pruning preserves it until replaced.
- R-GAM94: Startup refuses in one sentence if own version is gone (without R-QN65Y reopen) or still locked exclusively
  after 5 s (wording in R-HYEXX).
- R-HYEXX: Missing own version picks refusal wording from the installation record (cases in detail).

**Startup**

- R-8A7GJ: Pre-window refusals exit 1 with one `farhelm-desktop: ...` stderr line. Mac Console keeps the prefix. The
  critical alert drops it. See detail for retry and Mac reinstall advice.
- R-9ZXFW: Fill embedded helm `HelmArgs` from `FARHELM_HELM_PAYLOAD_DIR`, ensure-hosts (agent builds only), and
  `FARHELM_DESKTOP_DEVBUILD=1` (`scripts/devbuild-mac.sh` only).
- R-RAW9Z: `desktop.sock` (0600) is the Linux second-launch socket, active only while running; second launches pass
  their activation token and exit.
- R-WDP2K: Undelivered dictated recordings are in `voice-recordings` in the app's state directory. The app passes that
  folder to the GUI.
- R-PZE0Q: Standing brick-test filename announcements-test.json in `FARHELM_ANNOUNCEMENTS_PATH` reserves the pending
  announcement batch for the bell.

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

### R-XRXV5: What the started supervisor does not inherit

The reopen marker is the one R-QN65Y sets on a reopen. The app has a session's variables when it is opened from inside
one: `FARHELM_SESSION_ID`, `FARHELM_AGENT_ID`, `FARHELM_TAB_ID`, `FARHELM_SESSION_TOKEN`, `FARHELM_SUPERVISOR_SOCK` and
those of the Goose, Pi and OMP reporters. R-FF6BP says what removing the markers protects.

Accepted: on Linux, stopping the systemd scope of the enclosing session's agent or shell tab (R-CEY1Z) ends a desktop
app and local supervisor started manually in it, along with any terminal or agent hosts the nested supervisor started in
that scope (R-SCDAF). Sessions with hosts outside that scope survive in their own scopes and reconnect when Farhelm
reopens (R-FF6BP).

Why: Starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is unsupported
(R-EF0DR). Stripping these variables is a cheap safeguard. It provides no scope isolation for nested runs.

enforced_by: test:src/updater.rs::the_relaunch_command_removes_launch_only_settings,
test:src/lib.rs::the_started_supervisor_inherits_no_session_or_launch_variables, review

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

The line is plain text. Farhelm advises opening the app again and, on macOS only (R-8QWNH), explains how to install the
latest version if the window fails to open, the embedded helm fails to become ready or exits early, the local supervisor
fails to serve or connect in time, or a managed supervisor exits without a quoted error. Every other refusal keeps its
own text.

Why: a Finder or Spotlight launch has no terminal, so it needs a visible diagnostic.

enforced_by: test:src/lib.rs::native_refusal_commands_escape_each_surface_exactly,
test:src/lib.rs::internal_startup_failures_offer_reinstall_only_on_mac, review

### R-9ZXFW: What the app hands its embedded helm

These are `HelmArgs` fields; no command-line flag sets them. The devbuild flag is for a devbuild running on its own
state.

enforced_by: test:src/lib.rs::a_helm_started_with_an_ensure_hosts_file_lists_its_hosts, review

### R-RAW9Z: The second-launch socket

The socket is in the app's state directory. A second launch hands the app already open its activation token through it
and exits.

enforced_by: test:src/second_launch.rs::a_second_launch_hands_over_only_to_a_live_app_and_carries_its_token, review

### R-WDP2K: The recordings folder

The GUI's voice module owns what is in it (R-37E83). The folder needs no lock, since one app at a time uses the state
directory.

enforced_by: review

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
