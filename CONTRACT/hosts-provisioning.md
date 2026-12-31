+++
kind = "area"
scope = "Discovery-first Setup and Update, refusal rules, Update all, automatic remote updates, remote-host uninstall, no tmux, payload size and stall timeouts, idempotent re-registration"
+++

# Setting up, updating and uninstalling hosts

This part covers how the helm puts a supervisor on a remote host and keeps it current: discovery-first setup, the plan
it shows, Update and its refusals, Update all, automatic updates, provisioning without tmux, uninstall, and how payload
transfers are bounded. Which hosts and setups are supported is in part `hosts-supported-setup`; how the Hosts panel and
the attention list show this work is in part `hosts-ui`; Tensorlake sandboxes add their own setup in part
`tensorlake-hosts`.

## Summary

**Discovery-first setup**

- R-1GV0H: The helm can set up a remote supervisor itself, in the style of `herdr --remote`, with no separate host-side
  setup.
- R-TVFTQ: Adding a host is discovery-first: the helm connects over SSH and looks for that user's supervisor before
  offering anything else.
- R-5JEKM: If that user's supervisor is already running, even one started by hand, the helm uses it as-is and never
  restarts or replaces it during discovery.
- R-B0KKN: If no supervisor exists, the user is asked whether to set one up; one confirmed action installs it, sets up
  its per-user background service and registers the host.
- R-KTTYS: Before touching a host for initial setup, the helm states exactly what it will do (the files and where, the
  service, persistence) and proceeds only on confirmation.
- R-QS055: The setup question names the files and the systemd unit or launchd job it will write, and states persistence
  and reboot behavior for the host's OS, and on Linux that sessions may end at logout when lingering is refused; a run
  that could not turn lingering on repeats that and gives the administrator's command. A run that completes its steps
  also saves the warning and command (best effort, R-ADE27).
- R-7FTA7: Each setup path chip shows the helm's home-relative spelling where available and the full host path on hover;
  Copy plan copies the helm's exact plain-text confirmation.
- R-YPTV5: The user may skip the setup question for later additions from the same helm; the choice is shared by every
  client and does not change discovery.
- R-Y3802: Settings → Hosts has `Set up new hosts without asking` and `Remove hosts without asking`, on when that
  confirmation is skipped; they mirror the host dialogs' permanent answers.
- R-R7GRE: Provisioning is idempotent and doubles as recovery: re-running it, even from a new helm, re-registers the
  host with its sessions intact (after Take over if another helm owns it).
- R-CTVMY: Remote binary upload has its own step before installation. The open host row and progress hover card show
  received and total bytes only once the host reports file growth. While the helm first downloads the files from
  get.farhelm.io, both show the step that needs them running with **Downloading Farhelm**. Snapshot and container
  preparation keep their own text.

**What provisioning needs and does**

- R-361EN: Provisioning needs only SSH access plus, on the helm's machine, get.farhelm.io or a staged payload directory;
  reaching supervisors needs no port forwards, opened firewall ports or address configuration beyond the SSH
  destination.
- R-40358: Provisioning downloads go directly to get.farhelm.io, whose archive links redirect to the project's GitHub
  releases; there is no other download source to configure.
- R-5Z0H1: Neither get.farhelm.io nor GitHub relays or rendezvouses Farhelm sessions or connections; they are download
  sources the helm's own machine reaches directly.
- R-A3EK3: Nothing the supervisor does requires root: install, updates and operation run as the SSH user, in user-level
  systemd or launchd and user-owned directories.
- R-23V6X: If an optional provisioning step needs privileges on a host, provisioning says so and continues without it
  rather than escalating.

**Update**

- R-WXT75: Remote updates use the same one-use plan mechanism as setup; an Update click or the enabled automatic-update
  setting authorizes the update without a confirmation prompt.
- R-V0PFN: Update and Setup of an SSH host never downgrade. They install the helm's own build, refusing with both
  versions named whenever Update sees a host reporting a newer build, or either finds a newer build installed while
  nothing answers (a program that is missing, or that finishes without giving a readable version, doesn't block them).
- R-27MHZ: An Update that installed a release the helm downloaded fails, naming both versions, if the supervisor that
  answers afterwards reports an older build.
- R-XFK4F: Update refuses a host whose supervisor reports a database schema newer than the helm's build can open; that
  host needs a build at least that new.
- R-DKVDX: The newer-schema refusal names the host's schema, and helms from v0.31.0 on refuse rather than install a
  supervisor that would refuse the database.
- R-KFY6N: A host build below this release's upgrade floor blocks Update. Give recovery steps on separate lines. Stop
  the service (give Linux and Mac commands for a service Farhelm set up), name the reported executable, remove only
  Farhelm's installation (keep shared directories), then remove and set up the host again. Delete data only if the user
  accepts losing it.
- R-67TBP: Hosts' `Update all` sends each remote host's ordinary Update when its Update is available at the click; busy
  hosts are skipped, not queued, the local host is excluded, and each host keeps its own result.

**Automatic updates**

- R-TJ142: **Update remote hosts automatically** starts on for new and upgraded installations, even ones that turned it
  off before automatic updates became the default; turning it off after that saves a persistent opt-out.
- R-CST9V: The switch's help says the helm updates remote hosts as soon as updates are available while Farhelm is open
  and never updates its own machine this way; the choice survives helm restarts and takes effect at once. A failed save
  restores the last known value and shows an adjacent error.
- R-1JVBZ: While on, the helm starts the same authorized Update for every host the update badge marks, except those
  R-39HEM skips, protocol updates included, while Farhelm is open, even in the background.
- R-39HEM: Automatic updates exclude the local host, busy hosts, hosts with newer builds, hosts running a development
  build, hosts on another protocol version that this helm hasn't connected to with the entry's current connection
  settings, that report another identity than the entry records, or that this helm knows another helm manages and, until
  Farhelm restarts or a new identity is adopted, hosts whose latest run is a failed Uninstall; busy hosts are
  reconsidered when their work finishes.
- R-6WP69: Automatic update progress and failure are the ordinary Update progress and failure in Hosts; there is no
  separate automatic failure surface.
- R-ZXJSR: A failed automatic attempt or planning refusal is not retried until the host's connection incarnation changes
  after the failure or the helm restarts.
- R-8R68W: If an SSH host needs sign-in before an automatic update, the attention row offers **Answer** without taking
  focus, and other hosts still update.
- R-NNKM3: When a user-started Update or Uninstall shares that sign-in question, the user's action gets the answer
  first, and the automatic update waits for that run or 30 seconds (after a failed Uninstall it stays away: R-39HEM).
- R-6F85B: A cancelled, expired or failed sign-in counts as a failed automatic update; reconnecting or an explicit retry
  can give a fresh attempt, periodic probes cannot.
- R-VCJH0: Turning automatic updates off stops new automatic starts, planning in flight included, and cancels sign-ins
  opened only for them; shared sign-ins and accepted runs continue.
- R-E14TW: With a locally staged host build directory, automatic updates skip all hosts; Update and Update all started
  by the user still use that directory.
- R-R4XDT: The helm plans, starts and runs background automatic updates one host at a time with bounded waits, in a slot
  of their own (R-WWEPC), as long as the other hosts keep their interactive service; an update whose sign-in check has
  just succeeded (normally on the user's answer) may run beside it (in detail).

**No tmux**

- R-5E7BP: Setting up or updating a remote Linux host neither needs nor installs tmux.

**Uninstall**

- R-GW9SV: Removing Farhelm from a remote host is the uninstall item in that host's menu, with no command-line
  counterpart.
- R-D9RM5: Uninstall shows its plan, naming each path, before touching the host, and changes nothing until confirmed;
  the data directory and the hook files Farhelm set up for agents stay. The plan names the credential files that may
  remain and how to clear them first, and says what this Farhelm forgets (plan contents in detail).
- R-8TA7N: When terminal hosts or agent hosts cannot be confirmed ended, uninstall keeps the lib directory and leaves
  the host listed for a retry.
- R-YWC78: Uninstall has no tmux step: an earlier release's private tmux server that outlived a supervisor stopped
  before uninstall keeps running (accepted).
- R-ZCG2R: Setup and uninstall planning show in the folded row; confirming expands the run once, the user may fold it,
  success folds the row (exceptions in R-7RRYK) and failure opens it.
- R-ADE27: A manual or automatic Setup or Update that completes its steps saves any warnings across restarts (best
  effort, fallback in detail). A clean run or Adopt clears them. Adopt also removes the old installation's warning
  advice from the steps of a completed or failed Setup or Update. It keeps the failure explanation and leaves any newer
  run alone. If the final connection to the target failed with the identity the user adopts, Hosts keeps that run's
  advice. If the run ended without identifying the installation, Adopt removes the advice. Using a running supervisor as
  is keeps the saved warnings. Dismiss hides the indicator but leaves the warnings readable in Hosts. The same list
  stays dismissed. A changed list brings the indicator back.
- R-SJSYW: Uninstall refuses, naming them, while the host has any session not ended (unknown counts) or open terminal
  tab, and checks again at confirmation (accepted gap in detail; an offline retry, which can't check, warns instead:
  R-C8FF5).
- R-X4H7J: Uninstall refuses a disconnected host (offline retry: R-C8FF5), a supervisor running outside Farhelm's lib
  directory, and a lib directory that is a symbolic link (a link further up is not refused). It also refuses a host that
  containers or recipe images refer to (R-S6JK2).
- R-RZVT2: Removing a host from the list never touches it and stays available whatever its layout, except while
  containers or recipe images refer to it (R-S6JK2); uninstall refusals point to it, except the one for those containers
  or images on a connected host, and offer Remove for host states the list already shows as broken and when that refusal
  is for a host that is not connected.
- R-8E8F5: A successful uninstall removes the host and its cached sessions from the list and shows a dismissible
  one-line notice whose help names the kept data directory, the credential files that may remain there and what this
  Farhelm forgot.
- R-C8FF5: A partly failed uninstall keeps the host listed and continues on retry; an offline retry needs the unit file
  or plist gone and the unit not running or the job not loaded. The offline retry's confirmation says that sessions
  couldn't be checked and any still running will end.
- R-EZXJ6: Uninstall leaves the user's linger setting on Linux as it is.
- R-KA1G1: The helm's own machine has no uninstall in the hosts panel; Farhelm there is removed with
  `farhelm uninstall`.
- R-TR2ZQ: The hosts panel never installs a unit on the helm's own machine.

**Payload transfers**

- R-Q86B5: Each release-payload download the helm makes for provisioning has a simple size limit far above any real
  release; an oversized one fails with a simple message.
- R-AZHTV: Payload transfers while adding, installing on or updating a host have no fixed overall time limit; they time
  out only after they stop making progress.
- R-77V0C: An upload's stall clock starts once the file first exists on the host; before that it has no deadline of its
  own, and SSH keepalives and ordinary SSH and TCP behavior bound it.

## Rules

### R-1GV0H: The helm sets up hosts itself

enforced_by:
test:crates/farhelm/tests/provisioning_real.rs::provisioning_and_update_over_ssh_preserve_an_operable_session

### R-TVFTQ: Discovery first

Beyond R-S2AWK (at most one supervisor per user per host): adding a host starts by looking for that user's supervisor
over SSH.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::probe_registers_an_answering_supervisor_as_is, review

### R-5JEKM: A running supervisor is used as-is

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::probe_registers_an_answering_supervisor_as_is,
test:crates/farhelm-helm/src/provisioning.rs::confirmed_add_reprobes_and_uses_a_new_supervisor_as_is

### R-B0KKN: One confirmed setup action

There is no separate host-side setup. From the helm on the Mac, with helm-side access to get.farhelm.io or a staged
payload directory and nothing but passwordless SSH to a fresh Ubuntu host, the user provisions the host in one action:
the supervisor is installed and started without root, the host is registered, and sessions work with no further network
setup.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::positive_absence_returns_a_concrete_plan_without_touching_the_host,
test:crates/farhelm/tests/provisioning_real.rs::provisioning_and_update_over_ssh_preserve_an_operable_session, review

### R-KTTYS: Say exactly what setup will do

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::positive_absence_returns_a_concrete_plan_without_touching_the_host,
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::a_plan_after_add_host_closed_sets_up_nothing_with_the_preference_on,
review

### R-QS055: What the setup question says

On Linux it says the supervisor runs persistently and starts at boot, or, when lingering is refused, that it starts at
login and that sessions may end when the account's last login ends. A run in which lingering could not be turned on
repeats that and gives the command an administrator can run (`sudo loginctl enable-linger` with the account's name, or
with a placeholder when that name is not a plain one). On a remote Mac it names the job's label, says the job runs now
and restarts after a crash, and states the measured reboot behavior.

If the run completes its steps, Farhelm saves the logout warning and its command under R-ADE27.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_confirmation_names_every_run_step_exactly,
test:crates/farhelm-helm/src/provisioning.rs::conditional_linger_reports_both_outcomes,
test:crates/farhelm-helm/src/provisioning.rs::the_linger_command_names_only_a_plain_account, review

### R-7FTA7: Path chips and Copy plan

Copy plan copies the helm's exact plain-text confirmation, since selecting separate names and chips cannot produce that
text. The helm supplies both spellings and the text (R-0GMZM).

enforced_by: review

### R-YPTV5: Skipping the setup question

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::with_the_preference_on_a_plan_is_submitted_without_asking, review

### R-Y3802: The Hosts confirmation switches

Turning one off restores that confirmation; turning one on makes the same choice as the host dialog's permanent answer.
Changes take effect immediately in the current client. Each switch explains the current behavior, and each host dialog's
permanent answer points to the gear as the place to undo it.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::the_permanent_answer_also_stops_asking,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::the_permanent_answer_also_stops_asking, review

### R-R7GRE: Provisioning is recovery

Re-running provisioning against an already-provisioned host, including from a brand-new helm whose registry was lost,
detects the existing supervisor and re-registers the host. When another helm owns that supervisor, it re-registers the
host only after the user confirms Take over. Losing the helm never strands a provisioned host.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::probe_registers_an_answering_supervisor_as_is,
test:crates/farhelm-helm/src/provisioning.rs::takeover_discovery_waits_for_one_user_confirmation, review

### R-CTVMY: Upload is its own step

Why: so the user can tell when network transfer is still underway.

During a download from get.farhelm.io that step says **Downloading Farhelm** in the open host row and in the progress
hover card (R-CM77P). Files from a staged directory aren't downloaded, so there it runs without that text. The step
waits its turn again once the files are ready. A download made while preparing a snapshot or container image happens
inside that preparation's step, which keeps its own text.

Once the host reports that the file has grown, the running upload step shows received and total bytes (for example,
"12.4 of 48.2 MiB") from the host's periodic file-size reports. Before that it shows no amount (R-77V0C).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::upload_progress_publishes_only_new_amounts,
test:crates/gui/farhelm-gui/src/hosts/progress/tests.rs::running_messages_show_in_the_panel_and_card,
test:crates/farhelm-helm/src/provisioning.rs::failed_remote_upload_stops_before_install_and_update_can_retry,
test:crates/farhelm-helm/src/provisioning.rs::a_download_shows_on_the_step_that_needs_the_files, review

### R-361EN: What provisioning needs

The staged payload directory is a developer-facing, best-effort option (part `hosts-supported-setup`). With these in
place, provisioning and everyday operation work out of the box.

enforced_by: review

### R-40358: The download source

enforced_by: review

### R-5Z0H1: Download sources are not relays

The no-relay guarantee (R-9TEP1) still holds.

enforced_by: review

### R-A3EK3: No root

The integration is user-level systemd on Linux or launchd on a remote Mac.

enforced_by: review

### R-23V6X: Privileged optional steps are skipped

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::any_remote_linger_failure_degrades_instead_of_failing_the_run

### R-WXT75: Update shares setup's plan mechanism

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::the_menus_update_plans_then_confirms_under_the_hosts_key, review

### R-V0PFN: Setup and Update never downgrade

The user updates Farhelm on this computer instead. A running supervisor found by Setup is used as it is, without
installing (R-5JEKM, R-DMXPN), whereas Update refuses a running host reporting a newer build. When nothing answers,
planning and confirmation for both Setup of an SSH host (Add host and rerunning a failed setup) and Update each ask the
installed program for its version. If it gives none that can be compared, they go ahead, since Setup installs on a fresh
machine and Update is also how a stopped host is started again (R-N565P) and a missing program is put back. A connection
that fails, or a program that doesn't answer in time, stops the Setup or Update instead, because it says nothing about
the installed version. Setting up a sandbox doesn't ask, because it installs on a machine made for Farhelm. A base that
already holds supervisor state is refused instead (R-1435D).

Accepted gap: while nothing answers, neither checks the host's database version (R-XFK4F) nor the upgrade floor
(R-KFY6N), and they refuse because of another owner only while Hosts still shows Take over (R-QPEP8).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_running_a_newer_farhelm,
test:crates/farhelm-helm/src/provisioning.rs::setup_refuses_a_stopped_host_with_a_newer_farhelm,
test:crates/farhelm-helm/src/provisioning.rs::setup_stops_when_the_version_check_loses_its_connection,
test:crates/farhelm-helm/src/provisioning.rs::setup_goes_ahead_without_a_comparable_installed_version,
test:crates/farhelm-helm/src/provisioning.rs::confirmed_add_reprobes_and_uses_a_new_supervisor_as_is,
test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_stopped_host_with_a_newer_farhelm,
test:crates/farhelm-helm/src/provisioning.rs::update_asks_the_program_it_would_replace_on_a_stopped_host,
test:crates/farhelm-helm/src/provisioning.rs::update_goes_ahead_on_a_stopped_host_without_a_newer_farhelm,
test:crates/farhelm-helm/src/provisioning/backend.rs::installed_version_reads_the_real_program,
test:crates/farhelm-helm/src/provisioning/backend.rs::installed_version_fails_with_the_connection

### R-27MHZ: The old version still answers

Another supervisor on the host, started by hand or by a desktop app there, can keep the state directory in use so that
the updated service can't start. Update doesn't look for that supervisor or stop it (R-HNJRC). After an Update from a
staged directory nothing is compared, because its files carry no version.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::an_update_fails_while_the_old_build_still_answers,
test:crates/farhelm-helm/src/provisioning.rs::an_automatic_update_answered_by_the_old_build_is_not_repeated

### R-XFK4F: A newer database schema

This happens after a development build ran on the host.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_whose_database_schema_is_newer

### R-DKVDX: Older helms refuse a newer schema too

Beyond R-XFK4F (Update refuses a host whose schema is newer than the helm's build can open): the refusal names the
host's newer schema, and an older helm, from v0.31.0 on, refuses instead of installing a supervisor that would refuse
the database.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_whose_database_schema_is_newer, review

### R-KFY6N: Below the upgrade floor

The floor is checked against the build the supervisor reports. The remedy: stop the host's Farhelm supervisor service,
then remove its dedicated Farhelm installation directory, then remove the host from Farhelm and set it up again. The
refusal lists these steps on separate lines and gives the commands to stop the service on Linux and on a Mac for a host
Farhelm set up. It names the executable the host reported; that executable's parent may be a shared or custom binary
directory, in which case only Farhelm-owned files are removed and the shared directory stays. The host's data directory
can stay, or the user can delete it too if they accept losing it.

Accepted gap: a kept data directory comes with no promise that the new release can use every feature's old data.

Accepted gap: on a host whose earlier release ran sessions in its private tmux server, that server and any agents still
in it outlive the remedy's stop of the service (R-YWC78) and keep running after the host is set up again; this release
neither ends nor lists them, and, when the data directory was kept, shows those sessions as interrupted (R-4XKDA).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_below_its_upgrade_floor,
test:crates/farhelm-helm/src/provisioning.rs::upgrade_floor_commands_and_steps_survive_confirmation,
test:crates/farhelm-helm/src/provisioning.rs::upgrade_floor_advice_preserves_shared_directories_and_unknown_data

### R-67TBP: Update all

It makes the same authorized request as each host's own Update. A host's Update is available when it is a remote host
with nothing running or in flight on it that does not run a newer Farhelm. A host that another Farhelm owns has no
available Update, except on an older protocol version, or when nothing answers there and Hosts doesn't show Take over
(R-QPEP8). Nor does a sandbox or container on which setup has not yet recorded where Farhelm is installed (for a
sandbox, R-RHMWC), or one that is suspended, stopped, changing state, being deleted or shown with a failed deletion
(R-C4QBW, R-WP8W5). A host already busy with setup or another run is skipped rather than queued, so an add in flight
cannot turn the click into a delayed update after its setup finishes. Each remote host keeps its own validation,
progress and result, so one failure does not hide or delay the others.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::an_unfinished_setup_is_offered_again_without_a_run,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::update_all_updates_every_available_remote_host_and_skips_the_rest,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::update_all_lets_each_host_keep_its_own_result,
test:crates/farhelm-helm/src/provisioning.rs::a_user_can_update_a_skewed_host_that_another_farhelm_manages

### R-TJ142: Automatic updates start on

The switch is in Settings. Installations that turned it off before automatic updates became the default are turned back
on when they upgrade.

enforced_by: test:crates/farhelm-helm/src/store.rs::schema_91_clears_previous_automatic_host_update_opt_outs_once

### R-CST9V: The automatic-update switch

Beyond R-TJ142: the switch is in the Hosts section of Settings and is on unless explicitly turned off. The helm acts on
a committed change immediately. A failed save restores the last known value and shows an adjacent error.

enforced_by: review

### R-1JVBZ: What automatic updates start

Enabling the switch also considers hosts that already need an update.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_wake_without_a_window,
test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_wake_for_a_newly_eligible_host

### R-39HEM: What automatic updates skip

A busy host is reconsidered even if it became busy during planning. A host whose Uninstall failed is skipped until the
user starts another setup, Update or Uninstall there, or adopts a new identity for the host (R-NQMYN), so that an
automatic update doesn't undo the removal. Retrying the connection, editing the host, or discovering that the old
installation is still running doesn't end the skip.

On another protocol version, a host says who manages it only if its supervisor has the release that added this, or a
later one (R-FS03P). So this helm must have connected to the host before, and not have learned since that another helm
manages it. Changing the entry's connection settings (destination, Tailscale, program or state folder), adopting another
identity and importing settings each start this over. A host that reports another identity than the entry records is a
different installation (R-NEN0F), so it is skipped too.

Accepted gap: Farhelm forgets the failed Uninstall when it restarts.

Accepted gap: an entry from before Farhelm kept this record counts as connected to if it holds signs of an earlier
connection. If the first contact after that release is on another protocol version, a host that another helm took over
earlier can still be updated automatically once. An SSH host last reached before v0.47.0 can lack such signs; if it then
answers on another protocol version, it waits for the user's Update.

Why: for development builds, a devbuild under test put that build there, and the user's own Update can still put a
release back. An automatic update of a host that another helm manages can lock that helm out.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_skip_off_and_busy_then_remember_refusals,
test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_leave_a_host_alone_after_a_failed_uninstall,
test:crates/farhelm-helm/src/provisioning.rs::adopt_ends_only_the_failed_uninstall_pause,
test:crates/farhelm-helm/src/provisioning.rs::ending_the_failed_uninstall_pause_wakes_a_scan,
test:crates/farhelm-helm/src/provisioning/automatic.rs::eligibility_uses_age_and_protocol_without_downgrading,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::a_failed_uninstall_after_a_shared_answer_keeps_automatic_updates_away,
test:crates/farhelm-helm/src/manager.rs::a_skewed_host_keeps_who_manages_it,
test:crates/farhelm-helm/src/store.rs::who_manages_a_host_survives_reopen_and_goes_with_a_connection_edit,
test:crates/farhelm-helm/src/store.rs::schema_116_marks_the_hosts_this_helm_has_connected_to,
test:crates/farhelm-helm/src/provisioning.rs::a_user_can_update_a_skewed_host_that_another_farhelm_manages

### R-6WP69: No separate failure surface

enforced_by: review

### R-ZXJSR: No automatic retry

Switching the preference off and on does not clear this memory. A planning refusal starts no run: the helm logs the
reason and remembers it as a failed attempt under the same rule. The badge remains, and a manual Update from the host
menu can show the refusal.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::automatic_failed_run_is_not_retried_by_its_completion,
test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_skip_off_and_busy_then_remember_refusals

### R-8R68W: Sign-in before an automatic update

Answering the Setup question lets Farhelm plan and run the update automatically.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_automatic_setup_question_keeps_focus_in_an_untouched_window

### R-NNKM3: A shared sign-in question

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::manual_update_uses_a_shared_answer_before_automatic_update,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::a_shared_uninstall_answer_defers_automatic_update_until_expiry,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::a_failed_uninstall_after_a_shared_answer_keeps_automatic_updates_away

### R-6F85B: A failed sign-in is a failed attempt

The no-retry rule is R-ZXJSR. A fresh attempt comes from reconnecting to a host with an older protocol, or explicitly
retrying that connection. Periodic probes that keep seeing the same protocol mismatch preserve the previous attempt.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::cancelling_an_automatic_setup_question_waits_for_a_new_incarnation

### R-VCJH0: Turning automatic updates off

Cancelling a sign-in opened only for automatic updates preserves its retry opportunity: it does not count as a failed
attempt. A sign-in shared with an explicit Update or Uninstall continues.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::opt_out_cancels_only_automatic_checks_and_leaves_the_connection_eligible,
test:crates/farhelm-helm/src/provisioning.rs::accepted_automatic_run_outlives_listener_cancellation,
test:crates/farhelm-helm/src/provisioning.rs::automatic_admission_rechecks_committed_opt_out_without_consuming_retry

### R-E14TW: Staged builds turn automatic updates off

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::staged_payloads_require_manual_updates

### R-R4XDT: Automatic updates run one host at a time

Planning and admission serialize one host at a time with bounded waits, and an admitted automatic update holds the
helm's single automatic-update slot (R-WWEPC) until it ends, so the fleet scan starts at most one at a time. It never
takes an interactive provisioning slot, so other hosts keep their interactive service while it runs.

The exception is an update whose SSH sign-in check has just succeeded, normally because the user answered its sign-in
question (R-8R68W): it starts at once, beside the update holding the slot, instead of waiting for that update to end
while the answered sign-in lapses. A check that succeeds without asking anyone (the host's key became usable while the
check waited, say) is admitted the same way. Such an update takes no interactive slot either, so work the user starts is
no more delayed than with strictly one update at a time. Automatic updates can therefore overlap, by at most one for
each sign-in check that succeeds while another host's update runs.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update,
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::an_answered_sign_in_updates_beside_a_running_automatic_update_without_a_shared_slot,
test:crates/farhelm-helm/src/provisioning.rs::automatic_updates_run_one_at_a_time_without_taking_an_interactive_slot

### R-5E7BP: No tmux

Provisioning neither inspects, downloads, uploads nor installs any tmux. A tmux an earlier release left in Farhelm's
private lib directory is not removed by setup or Update (uninstall removes it with the directory, R-D9RM5). Where
`farhelm` also lives in that directory, it comes first on the `PATH` sessions start with, so a `tmux` typed in a session
there runs that copy rather than the user's own (accepted gap).

enforced_by: review

### R-GW9SV: Uninstall is a host action

enforced_by: review

### R-D9RM5: Uninstall's plan

The helm plans the removal over SSH. The plan: the supervisor's user service and its unit file or launchd plist go; any
terminal hosts and agent hosts are ended; Farhelm's private lib directory with the binary is removed, together with any
tmux binary an earlier release left there. Each file or directory is named by its path on the host, hosts without their
socket paths. The host's Farhelm data directory stays, named by its path, with a note that deleting it by hand removes
the data too. The note also says that, if managed checkouts were used, hidden `.farhelm-spares` folders inside checkout
folders stay and can be deleted by hand after uninstalling. The plan does not look for them. The hook files Farhelm set
up for Grok and Antigravity (R-HR0F4) stay too; when they exist in their standard places, the plan names them and says
how to delete them. The plan names a hook folder such as Antigravity's plugin folder only when the path is a real
directory. It skips files and symbolic links at that path. The last step explains that this Farhelm forgets the host's
settings, recent folders and recent setups, that its sessions, ended ones included, leave the list and lose their
groups, pins, mutes and read marks, and that container templates using the host need another one. The note about the
data directory says that session data stays there. It also says that the directory may still hold the GitHub token
(`github-token`) and Claude Code or Codex API tokens (`agent-credentials`), and how to clear them before uninstalling.
It says so whatever the host's current choices are, because an earlier removal may not have reached the host (R-42X20).
The plan never promises that setting the host up again brings anything back.

Accepted gap: a Grok hook file under a custom `GROK_HOME` is not found or named.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::uninstall_plans_the_removals_and_names_the_kept_data,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_only_names_real_remote_hook_folders,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::the_menus_uninstall_plans_asks_runs_and_leaves_a_notice,
test:crates/farhelm-helm/src/provisioning.rs::a_retry_without_a_program_path_does_not_take_a_hook_file_for_the_program

### R-8TA7N: Hosts that cannot be confirmed ended

This holds for terminal hosts and agent hosts alike, and for a data directory that holds only agent hosts: uninstall
keeps the lib directory when either kind cannot be confirmed ended.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::uninstall_stop_runs_the_host_stop_whenever_a_host_directory_exists,
test:crates/farhelm-helm/src/provisioning/macos.rs::an_agents_directory_alone_runs_the_host_stop, review

### R-YWC78: No tmux step in uninstall

Uninstall's own stop of the supervisor's service ends whatever still runs under it, an earlier release's private tmux
server included; an ordinary stop or restart of the service ends only the supervisor. The server that survives is one
that outlived a supervisor stopped before uninstall: on a host never updated to the releases from v0.39.0 that ended it
at startup, or one where that ending failed and whose supervisor was later stopped.

enforced_by: review

### R-ZCG2R: Setup and uninstall progress in the row

While the helm prepares a dialog, neither action changes the global details switch. Confirming closes the dialog, and
the running row expands once to show the helm's steps on the same rail as the plan. A folded run stays folded until
another run begins; the inline status still says setting up or uninstalling and shows the step count, the current step
and the elapsed time. Failure opens the row for its reason, shown on the step that failed or, when a check before the
first step failed, on the run.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_running_setup_opens_its_row_once_and_collapse_folds_it,
test:crates/gui/farhelm-gui/src/hosts/progress/tests.rs::a_running_setup_opens_its_row_until_folded,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_failed_setup_opens_its_row_with_the_step_and_the_reason,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_preflight_failure_copies_the_run_error

### R-ADE27: Warnings that stay on the host

The row still folds (R-ZCG2R) and shows a plain-language indicator. Opening Hosts does not clear the warning. The open
row shows each warning once, with any administrator's command (R-QS055). Different warnings from a later run are shown
again even if the earlier ones were dismissed. A failed run, or a Setup that used a running supervisor as it was, leaves
the stored warning alone, and so does editing the host's connection settings (R-MXNY1). Adopting a new identity clears
it (R-NQMYN). It is never exported or imported (R-YDKKK, R-YQD2C).

Saving the warning is best effort. If it fails, Farhelm logs it, the finished run still counts as done, and the warning
shows only in that run's steps in Hosts until Farhelm restarts, another run replaces it or the user adopts a new
identity. Adopt removes the old installation's warning advice even if a later step failed. Hosts keeps the run, its step
results and the reason it failed. A newer run that started while Adopt was in progress keeps its own messages.

Setup or Update can install Farhelm on a replacement before learning its identity. If the run's final connection to the
target failed with the identity the user then adopts, Hosts keeps that run's step advice for the replacement. If the run
ended without learning which installation it reached, Adopt removes the advice.

Accepted gap: Farhelm doesn't notice when the cause is fixed some other way, for example by running the administrator's
command or with **Keep sessions running** on a container host (R-8A4M7). The warning then stays until the next clean
Setup or Update, or Adopt, or the user dismisses it.

enforced_by: test:crates/farhelm-helm/src/store.rs::provisioning_warnings_survive_reopen_and_clear_on_adoption,
test:crates/farhelm-helm/src/provisioning.rs::adopt_retires_old_commands_but_keeps_completed_and_failed_runs,
test:crates/farhelm-helm/src/provisioning.rs::adopt_keeps_advice_from_the_replacement_that_refused_attach,
test:crates/farhelm-helm/src/store/config_bundle.rs::provisioning_warnings_never_travel,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::a_setup_warning_is_shown_once_and_stays_through_reconnect, review

### R-SJSYW: Uninstall refuses while sessions run

Accepted gap: a session or tab started on the host while removal runs may be ended with it. The confirmation-time check
is sufficient, though an implementation may check more strictly; nothing requires another check during the removal.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_running_sessions_and_live_tabs_by_name,
test:crates/farhelm-helm/src/provisioning.rs::a_session_started_after_planning_fails_the_run_before_any_change

### R-X4H7J: Uninstall's other refusals

A host it cannot check because it is not connected is refused (R-C8FF5 has the offline retry). The symbolic-link refusal
names where the link points; a link further up the path, such as a linked home directory, is not refused.

Why: removing a symlinked lib directory would remove only the link.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_lib_directory_that_is_a_symlink,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_that_containers_refer_to,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_hosts_whose_removal_farhelm_does_not_own,
test:crates/farhelm-helm/src/provisioning.rs::an_unconnected_host_is_refused_unless_its_unit_file_is_gone

### R-RZVT2: Remove is the way out

The refusal points to Remove as the way to stop using the host without uninstalling. The broken states are those the
host list already shows: incompatible versions, an unverified or changed identity, or entries reporting the same Farhelm
ID. For those, Uninstall’s refusal also explains the remedy. The refusal for containers or recipe images names what to
clean up. For a host that is not connected it also offers Remove, which can lead to **Forget this host** (R-S6JK2). A
host in a broken state gets that state's refusal, with its Remove offer, even when it holds containers.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_with_an_identity_problem,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_that_containers_refer_to,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::a_refused_plan_opens_the_refusal_dialog_with_remove_only_when_marked,
test:crates/farhelm-helm/src/provisioning/http.rs::only_typed_uninstall_remedy_sets_the_remove_header

### R-8E8F5: A successful uninstall

The host goes as removing it does. The window that confirmed shows the notice; its hover text and accessible name give
the kept data directory, the credential files that may remain there and the same local losses as the plan (R-D9RM5), a
copy control copies that path, and × dismisses it.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::the_menus_uninstall_plans_asks_runs_and_leaves_a_notice,
test:crates/farhelm-helm/src/provisioning.rs::a_confirmed_uninstall_runs_in_order_and_forgets_the_host

### R-C8FF5: A partly failed uninstall

The host's steps show what is left, and choosing uninstall again continues from there. A loaded launchd job counts as
able to start even with no running process, so deleting its plist alone does not permit an offline retry.

Why: a running or startable supervisor may have sessions the retry cannot check.

Sessions can outlive a stopped supervisor, and without a connection Farhelm can't list them. The offline retry's
confirmation therefore warns that the host couldn't be checked and that any session still running will end. It warns
rather than refuses, because refusing could leave the host impossible to finish. A retry on a connected host checks its
sessions as usual (R-SJSYW) and has no such warning.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it,
test:crates/farhelm-helm/src/provisioning.rs::an_unconnected_host_is_refused_unless_its_unit_file_is_gone,
test:crates/farhelm-helm/src/provisioning/plan.rs::mac_uninstall_removes_plist_before_stopping_and_keeps_data,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::a_plan_with_unchecked_sessions_warns_above_its_steps,
test:crates/farhelm-helm/src/provisioning/macos.rs::inspection_keeps_idle_jobs_active_and_preserves_path_spaces

### R-EZXJ6: Linger stays

enforced_by: review

### R-KA1G1: No uninstall for the helm's own machine

The command is in part `install-local`.

enforced_by: review

### R-TR2ZQ: No unit on the helm's own machine

Beyond R-KA1G1: the panel installs nothing there either; R-8E43S says what the local row offers instead.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::an_absent_local_supervisor_cannot_be_installed_through_update

### R-Q86B5: A sanity limit on payload downloads

The threshold is an implementation choice with ample headroom. It is only a check against pathological responses, not a
quota system or a general resource-isolation feature; keep the implementation simple rather than adding elaborate
recovery or UX. It concerns the helm's release-payload downloads, not the standalone installer (`scripts/install.sh`) or
attachment uploads.

enforced_by:
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::an_oversized_asset_content_length_is_refused_before_reading,
test:crates/farhelm-helm/src/provisioning/release_payloads.rs::an_oversized_asset_stream_is_removed_at_the_cap

### R-AZHTV: Transfers time out only on stalls

This covers the helm downloading a release and sending its files to the host. It is a deliberate exception to R-2N1JJ: a
payload transfer is long on any link, so a fixed limit there is a failure, not a missed accommodation.

Why: a release is tens of megabytes, and a fixed limit fails a slow but working connection at the same point on every
retry with nothing pointing at the link speed; a stall limit still catches a transfer that has stopped receiving bytes.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::transfer_capture_uses_remote_bytes_after_slow_setup,
test:crates/farhelm-helm/src/provisioning.rs::transfer_capture_stalls_after_input_and_progress_stream_close, review

### R-77V0C: When an upload's stall clock starts

Before the file appears, a slow SSH connection setup has no byte-progress signal to tell it from a stall. Ordinary SSH
and TCP behavior bounds setup before SSH establishes a connection, and once a shared connection is established its
keepalives can end it when the host stops answering.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::transfer_capture_uses_remote_bytes_after_slow_setup, review
