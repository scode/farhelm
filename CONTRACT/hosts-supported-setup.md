+++
kind = "area"
scope = "Supported host targets and setups: v1 platforms, supervisor as plain process under systemd user units / launchd, remote Mac paths, ownership of units and plists, permissions on dedicated dirs, best-effort setups and hand-edited units"
+++

# Supported host setups

This part says which hosts provisioning targets, how the supervisor is integrated with each platform, which setups are
supported and which are best effort, and what provisioning may and may not do to the directories, units and plists it
meets. How setup, Update and uninstall behave is in part `hosts-provisioning`.

## Summary

**The supervisor and its integration**

- R-FNKWQ: The supervisor is a plain command-line process on every platform: `farhelm supervisor run` in a terminal
  gives a working host, on Linux as long as the account's systemd user manager works, and system integration is layered
  on top.
- R-CK9VV: On a remote Linux host, v1's system integration is user-level systemd units that start at boot (or at login
  when lingering is refused, R-QS055); never system units, never root.
- R-XYJNF: A remote Apple-silicon Mac set up over SSH gets a per-user launchd job that runs the supervisor right away
  and restarts it after a crash.
- R-6CS4N: After a remote Mac reboots, reconnecting over SSH does not load its launchd job (Update in the host menu
  starts it); whether the job loads at screen login is unverified (known gap).
- R-X4HJ6: The app checks this computer before opening. It opens for a duplicate built-in entry (R-JWFRY) or a
  compatible ownership refusal (R-QPEP8). Only the latter offers Take over, which the app never does by itself.
  Incompatible protocols prevent opening and takeover. The refusal identifies the older side and the last known other
  Farhelm by short ID when available, warns of possible disconnection and gives local recovery steps without rebooting.
- R-WYD8B: The desktop app has no helmless mode in v1: it always runs its own helm.

**Targets**

- R-WSXKJ: V1 provisioning targets Linux hosts with a usable systemd user manager on x86_64 or aarch64, and
  Apple-silicon Macs over SSH; an Intel Mac cannot be set up this way.
- R-AV7W7: On Linux the distribution is not a requirement: nothing provisioning does is distribution-specific, and the
  plan names the distribution it found rather than refusing.
- R-ET42T: Hosts whose basic tools come from BusyBox are not a supported target; Farhelm accommodates them only where
  that takes a trivial change.
- R-5TGQN: A Linux host on an architecture with no payload falls back to the best-effort manual path of running the
  binary yourself. Setup and Update refuse a Linux host without a usable systemd user manager and say what it needs.

**Remote Macs**

- R-24ZQJ: Remote Mac setup installs `farhelm` in ~/.local/lib/farhelm, keeps state in ~/.local/state/farhelm, and
  writes ~/Library/LaunchAgents/io.farhelm.supervisor.plist for the SSH user's launchd domain.
- R-X6YMD: There is no macOS version floor; inspection refuses a Mac missing a command the setup path needs, naming that
  command.
- R-5SQ6A: Setup, Update (manual, Update all and automatic) and uninstall are refused on a remote Mac with the Farhelm
  desktop app installed; discovery still adopts a supervisor already running there.
- R-CAMDZ: A remote Mac with the desktop app is offered no manual-start workaround, and a final setup or Update probe
  that finds no supervisor checks for the app again before writing to the Mac.
- R-8P7CR: A remote Mac's supervisor is the `io.farhelm.supervisor` launchd job; its loaded plist must be the planned
  plist before setup replaces the job or uninstall stops it (hand-edited plists are best effort, R-E9WDY).
- R-H1T6N: The desktop-app refusal keeps remote-Mac setup, Update and uninstall from sharing the desktop app's
  installation.

**Supported and best-effort setups**

- R-PQN2N: The supported way to install, update and remove a remote supervisor is the hosts panel's setup, Update and
  uninstall, on the hosts provisioning targets.
- R-HNJRC: Every other supervisor setup (run by hand, the standalone installer, user-written or drop-in units, other
  paths, untargeted hosts) is best effort; setup and Update may simply refuse it clearly (accepted).
- R-JHYJ3: Setup and Update may treat the layout they install as their own and re-apply its service settings (on Linux,
  start at boot and linger) on every run, within the directory rules.
- R-TXR86: Remote setup, Update and uninstall checks use the results their commands report; a step fails if its command
  ends without reporting its result, even when SSH reports success.
- R-FSTTT: Switching a host to a best-effort setup while a panel setup or Update is queued or running is best effort; a
  visible failure is enough, and no mid-run re-check is needed (accepted).

**Directories and permissions**

- R-AQTS5: Provisioning may enforce permissions only on directories dedicated to Farhelm: its private lib directory and
  the supervisor state directory.
- R-8X4A5: Provisioning leaves the permissions of existing shared directories it uses as they are, creates missing ones,
  and reports permissions that block installation instead of changing them.
- R-JWNW2: Trust in the helm does not authorize incidental changes to unrelated host configuration during provisioning.
- R-ZATXP: Install directories other local accounts can write to are unsupported; installation, update, recovery and
  uninstall guarantees assume only the user can write them (accepted).

**Units and plists**

- R-8FMG8: On a Linux host provisioned from the hosts panel, `farhelm-supervisor.service` belongs to provisioning: setup
  and Update may replace it and uninstall may remove it (a removed command's units in detail).
- R-1X8AN: A hand-written unit under that exact name on a host the user asks Farhelm to provision is the user's to move
  aside first; provisioning does not tell it apart from its own.
- R-7FE3N: Farhelm's systemd units use the `simple` service type, or leave it unset, with one start command.
- R-5MX6K: Setup and uninstall refuse a Farhelm unit changed to another service type as unrecognised; best effort, since
  an edit can hide the change.
- R-8PRTJ: Hand-editing a Farhelm service unit or a remote Mac's launchd plist voids the ownership and refusal
  guarantees of the panel's setup, Update and uninstall for it; unedited units keep them (accepted).
- R-E9WDY: A hand-edited supervisor plist has the same best-effort status as a hand-edited systemd unit.

## Rules

### R-FNKWQ: The supervisor is a plain process

That path always exists, on any platform. System integration (systemd units, launchd jobs, the desktop app's detached
start) is layered on top of it, not baked in. On Linux, starting sessions also needs a usable systemd user manager for
the account, however the supervisor itself was started.

Why: it is how you try Farhelm without a bunch of fuss.

enforced_by: review

### R-CK9VV: User-level systemd units on Linux in v1

When lingering is refused, the units start at login instead of at boot (R-QS055).

Why: auto-start at boot is what the durability promises assume.

enforced_by: test:crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text, review

### R-XYJNF: A launchd job on remote Macs

The Mac gets the job instead of systemd units.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs::remote_macos_setup_update_crash_recovery_and_uninstall

### R-6CS4N: A remote Mac after a reboot

This is why setup tells users to choose Update in the host menu after a reboot.

Known gap: automatic loading of the job at screen login is unverified.

enforced_by: test:crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs::remote_macos_reboot_job_measurement,
review

### R-X4HJ6: The Mac's supervisor has an owner too

The Mac runs a normal supervisor. A second helm must take it over explicitly. Even after losing its registry the app
offers Take over in Hosts on a compatible ownership refusal. For a duplicate, Hosts names the entry that already holds
this computer so the user can remove an extra SSH entry and choose Retry on the built-in entry.

On a protocol mismatch the other Farhelm's four-character ID may come from an earlier connection. Changing versions can
disconnect that Farhelm.

enforced_by: test:crates/farhelm-helm/src/manager.rs::takeover_recovers_the_local_host_after_a_failed_dial,
test:crates/farhelm-desktop/src/lib.rs::the_startup_wait_ends_once_the_local_state_is_settled,
test:crates/farhelm-desktop/src/lib.rs::a_refusing_local_supervisor_ends_startup_with_its_state_and_remedy, review

### R-WYD8B: No helmless mode in v1

enforced_by: review

### R-WSXKJ: V1 provisioning targets

An Intel Mac has no payload.

enforced_by:
test:crates/farhelm-helm/src/provisioning/backend.rs::mac_reach_refuses_intel_missing_commands_and_desktop_ownership,
test:crates/farhelm-helm/src/provisioning.rs::reach_output_parser_covers_platform_and_tool_boundaries

### R-AV7W7: Any Linux distribution

The project's CI exercises Ubuntu.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::confirmation_host_line_names_the_distro_or_says_unknown

### R-ET42T: BusyBox hosts

BusyBox means basic command-line tools that do not come from GNU coreutils or its usual replacements. Farhelm spends no
further complexity on them.

enforced_by: review

### R-5TGQN: The manual fallback

The manual path is best effort under R-HNJRC. Discovery still adds a supervisor that already answers on a host without a
usable user manager; it starts sessions once that manager works (R-FNKWQ).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::manual_fallback_retains_nothing_and_mutates_nothing,
test:crates/farhelm-helm/src/provisioning.rs::reach_output_parser_covers_platform_and_tool_boundaries

### R-24ZQJ: Remote Mac paths

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::production_layout_uses_the_exact_deployment_paths

### R-X6YMD: No macOS version floor

The commands include a working `readlink -f`. Farhelm keeps no version floor or fallback implementations.

enforced_by:
test:crates/farhelm-helm/src/provisioning/backend.rs::mac_reach_refuses_intel_missing_commands_and_desktop_ownership,
test:crates/farhelm-helm/src/provisioning/backend.rs::mac_reach_reports_missing_date_before_planning

### R-5SQ6A: A Mac with the desktop app

The app counts as installed when ~/Applications/Farhelm.app or /Applications/Farhelm.app exists. The refusal says so
without suggesting starting a supervisor by hand. Discovery still runs first, so a supervisor already running there, the
app's included, is adopted without restarting or replacing it, once the user confirms Take over if another helm owns it.
The desktop app's own local supervisor is unchanged by this.

enforced_by:
test:crates/farhelm-helm/src/provisioning/backend.rs::mac_reach_refuses_intel_missing_commands_and_desktop_ownership,
test:crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target

### R-CAMDZ: No workaround, and a final re-check

Beyond R-5SQ6A: the refusal stands as stated there.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target

### R-8P7CR: The launchd job and its plist

Beyond R-24ZQJ (the plist's path): a remote Mac uses this job instead of a systemd unit, and a loaded job whose plist is
not the planned one is not replaced or stopped, subject to R-E9WDY.

enforced_by: test:crates/farhelm-helm/src/provisioning/macos.rs::refresh_refuses_a_foreign_loaded_plist_before_mutation

### R-H1T6N: Why the desktop-app refusal exists

The refusal is R-5SQ6A.

enforced_by:
test:crates/farhelm-helm/src/provisioning/backend.rs::mac_reach_refuses_intel_missing_commands_and_desktop_ownership

### R-PQN2N: The supported setup

enforced_by: review

### R-HNJRC: Best-effort setups

Confirmed by the maintainer on 2026-09-28.

These setups exist mainly for people working on Farhelm itself: a supervisor started by hand with
`farhelm supervisor run`, one installed with the standalone installer (`scripts/install.sh`), one run by a unit the user
wrote or changed with drop-ins, one at paths other than the layout setup installs, or a host provisioning does not
target. Do not spend significant complexity making setup or Update detect, adapt to, coexist with, or preserve them;
refusing with a clear message is enough.

enforced_by: review

### R-JHYJ3: Setup owns its layout

The directory rules are R-AQTS5, R-8X4A5 and R-JWNW2.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::conditional_linger_reports_both_outcomes, review

### R-TXR86: Steps report their own results

enforced_by: test:crates/farhelm-helm/src/provisioning/backend.rs::remote_shell_uses_the_record_when_ssh_reports_zero,
test:crates/farhelm-helm/src/provisioning/backend.rs::remote_put_fails_when_ssh_hides_the_upload_error

### R-FSTTT: Switching setups mid-run

Confirmed by the maintainer on 2026-10-11.

The panel run may act on the binary that setup now uses.

enforced_by: review

### R-AQTS5: Dedicated directories

Provisioning may create these directories with explicit modes and repair their permissions.

enforced_by: review

### R-8X4A5: Shared directories keep their permissions

The shared directories are those that merely hold Farhelm's executable or service files: the systemd user-unit directory
or the Mac's ~/Library/LaunchAgents and, when the registered binary lives outside the lib directory, that binary's own
directory (such as a shared executable directory). A missing shared directory is created; an existing one is left
exactly as it is. Permissions that prevent installation are reported as the obstacle rather than silently changed.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::ensure_directories_leaves_existing_shared_directories_alone

### R-JWNW2: No incidental host changes

enforced_by: review

### R-ZATXP: Directories others can write to

The directories are provisioning's lib, state and binary directories on a host, a shared directory it writes into, and
the standalone installer's install directory (~/.local/bin). Keeping them writable only by the user is the user's
responsibility. A group-writable or sticky shared directory is outside what the installer's lock, journal and backup
safeguards defend against. An account that can only read the desktop app's install folder can still hold its
installation lock; R-1FC7C accepts that.

enforced_by: review

### R-8FMG8: The supervisor unit belongs to provisioning

That includes a unit an earlier release's `farhelm helm setup` wrote there, marked `# managed-by: farhelm helm setup`,
which provisioning treats like any other unit since that command was removed. The panel's uninstall applies its usual
refusals, which normally refuse such a host because its supervisor runs a `farhelm` from outside Farhelm's lib directory
(R-X4H7J).

enforced_by: review

### R-1X8AN: A hand-written unit of the same name

enforced_by: review

### R-7FE3N: The simple service type

`simple` is systemd's default, which is why a unit may leave the type unset.

enforced_by: test:crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text

### R-5MX6K: Other service types are refused

Such a change is a hand edit, so the refusal is best effort under R-8PRTJ: an edit that hides the type or a start
command from Farhelm's reading may not be refused.

Why: Farhelm reads a unit's one start command to learn which program it runs, and only a `oneshot` unit can list
several.

enforced_by: review

### R-8PRTJ: Hand-edited units

Confirmed by the maintainer on 2026-10-14.

The guarantees voided are those about how operations that read the unit identify its owning installation and treat its
service. An edited unit may be attributed to the wrong installation, so an operation may overwrite, stop or remove
another installation's service. Farhelm need not detect or defend against these edits; its ownership and refusal
guarantees, including R-5MX6K's service-type refusal, do not cover them.

enforced_by: review

### R-E9WDY: Hand-edited plists

The same exception as R-8PRTJ, stated beside the launchd rules (R-8P7CR) it qualifies.

enforced_by: review
