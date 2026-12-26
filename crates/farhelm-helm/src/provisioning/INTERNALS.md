# Provisioning: internals

Rules for changing provisioning itself: how it reaches a host and learns a command's result, the mechanics behind the
service files and uninstall's checks, the automatic-update sign-in bookkeeping, the snapshot preparer's wiring, the
payload cache and key files, and the one test that runs it against another distribution.

## Summary

**Reaching a host**

- R-GDKME: Provisioning runs in the helm over the common remote route: system SSH, or local or SSH-nested Podman exec.
- R-R0Y41: The `farhelm` binary is streamed into `~/.local/lib/farhelm/` through the common route with `cat` into a
  nonce temporary, digest-checked, then renamed; never sftp.
- R-6TQR6: The upload's stall timeout starts once the host's temporary file exists and renews only on its verified
  growth, reported over the upload's own ssh stdout every two seconds and at EOF.
- R-JSKTR: Inspection chooses the OS with `uname -s` before any systemd command.
- R-M57EV: Every host's provisioning SSH scripts set `XDG_RUNTIME_DIR=/run/user/<uid>` when it is unset and that
  directory exists; local scripts are unchanged.
- R-928SP: Payload targets are Linux x86_64, Linux aarch64 and macOS aarch64; Linux keeps the serialized names `x86_64`
  and `aarch64`, and Intel Macs have no payload.
- R-3VAC4: Every remote Darwin `stat` call uses `/usr/bin/stat` regardless of PATH, uninstall included.
- R-BZWDM: Transfers read their temporary file's size with BSD `stat` on Darwin and GNU `stat` on Linux; artifact mode
  inspection makes the same choice.
- R-0DYAA: `EnsureDirectories` marks each directory dedicated (converged with `install -d -m`) or shared (`install -d`
  only when missing); the confirmation says an existing shared one keeps its permissions.

**Command status records**

- R-2TYD7: Every remote setup command reports its exit through a tagged `farhelm-command-status-v1` stderr record; a
  missing or invalid record fails the step, and SSH exit 255 is a transport failure.
- R-6GT58: A local transport terminated by a signal takes precedence over a received status record.
- R-AY3TB: A finished probe hello proves a supervisor answered, so the probe can stop without waiting for the record.
- R-WSWT6: The status record goes to stderr only. SSH provisioning routes prepend a per-invocation
  `farhelm-stdout-start-v1` line on stdout and strip a bounded prefix through it, leaving the command's payload data and
  framed messages unchanged.

**Service files**

- R-689M8: Update's restart SSH bound is the 30-second command bound plus 90 seconds; Uninstall's stop step adds the
  same 90 seconds to its own bound.
- R-88BF2: Remote Linux provisioning has no check of its own for the supervisor-unit ownership rule: a legacy
  `farhelm helm setup` unit is replaced or removed like provisioning's own.
- R-AVG5J: Update boots out the loaded Mac job, confirms it is absent, then bootstraps the new plist; rewriting the
  plist alone is not enough.
- R-W7X1E: After bootout, Update and Uninstall poll the job (every 0.2 s for ten polls, then every second) until 75
  seconds have passed, so launchd's own kill comes first; their SSH bounds include the wait.
- R-37XPM: Neither Update nor Uninstall uses `launchctl disable`, whose persistent override would stop a later setup
  from starting the job.
- R-JYVAC: launchd actions are explicit members of the same frozen action list as Linux actions; there is no separate
  service-manager abstraction.
- R-E3TW5: Mac inspection verifies the user's launchd domain first and accepts only launchctl's specific missing-job
  answer as absence; other failures refuse.
- R-CKS3J: A loaded Mac job's plist path must match the frozen planned path under the same canonical-path and
  home-normalization guards as the Linux unit fragment.

**Uninstall mechanics**

- R-PTQC6: Uninstall freezes the `farhelm` binary, the state directory and every path in the plan before confirmation;
  nothing is re-derived at run time.
- R-VFTYR: Reloading the user manager after removing the unit file makes the stop use systemd's default control-group
  kill, ending the supervisor and everything in its group.
- R-W9YGA: The stop action then ends the state directory's terminal and agent hosts with the plan's
  `farhelm internal stop-terminal-hosts --state-dir`, before the lib directory goes.
- R-D5CQS: `stop-terminal-hosts` runs whenever the state directory's `hosts` or `agents` exists, whatever kind of entry
  it is, and is skipped only when both are positively missing (any other lookup failure fails the step); only exit 0
  counts, and anything else fails the step and keeps the host for a retry.
- R-9JSRZ: After exit 0 the step removes leftover sockets and then `hosts` and `agents` themselves; anything else left,
  or a failed removal, fails the step naming what is left.
- R-2Y9Q9: The helm allows `stop-terminal-hosts` 30 seconds plus start-up room on top of the step's other bounds; this
  is this build's bound, not a promise across releases.
- R-F8F56: Home normalization replaces only a resolved path's home-equivalent prefix with the login home's spelling, and
  keeps it only if both full paths are the same file (exceptions in detail).
- R-YWXCQ: Planning refuses a lib directory that is itself a symlink, dangling included, before any other check of what
  the host inspection found; the removal tests `-L` again in the `rm`'s shell.
- R-83Q3Z: The state check also refuses when the state directory is inside the lib directory in either spelling, before
  or after home normalization.
- R-ETZKV: The state check also refuses when the host's same-folder test finds the state directory's unnormalized path,
  or a folder above it, is the lib directory; that test never accepts a path.
- R-BTC91: A host row with no recorded state directory uses the supervisor's default as the host's own environment
  resolves it, `XDG_STATE_HOME` included.
- R-P734W: Host deletion can finish while discovery or a place check holds the SSH route lock; the mode editor still
  takes that lock exclusively to change the SSH policy.

**Registration**

- R-E7B3B: A probe started against an existing row carries that row's id and entry UUID through discovery and
  confirmation.
- R-3YN10: The registration transaction checks its destination before converging, and refuses a discovery reply for an
  entry that was deleted or moved meanwhile.
- R-9BSK9: The `new_entry` marker rides only the pending confirmation; the registration derived from the inserted row
  carries none, so later registrations converge.
- R-S6Q48: Run admission checks the plan's frozen SSH destination and Tailscale mode against the row under the
  provisioning lock before using the plan.

**Automatic updates**

- R-ZEAR5: Automatic Update runs the setup sign-in preflight after planning releases its slot, with one automatic
  attempt per host and connection incarnation (in detail).
- R-P94FS: Opting out of automatic updates releases auto-only checks under the admission lock; a manual caller that
  already joined keeps its check (in detail).
- R-RTNHX: An explicit Update or Uninstall that finds a pending automatic check reserves first use of its success and
  takes manual ownership of its question; the automatic run yields.
- R-6V7AK: A devbuild helm saves automatic remote-host updates as off when no choice is saved, after migrating its
  database, so it never updates shared hosts on its own.
- R-F5RFS: The remote upgrade-floor check adds no protocol field, host state or automatic-update scheduling rule.

**The snapshot preparer**

- R-QCMT2: The snapshot preparer is built from the already selected provisioning backend, payload source and layout, and
  owns no manager, host row, delivery service or tunnel.
- R-GYNR5: Every preparer SSH operation uses its own one-shot `SystemBackend`; ordinary host provisioning keeps its
  shared connection.

**Payloads and keys**

- R-16YFG: The helm's only host-payload download source is this build's own release on get.farhelm.io; there is no
  mirror setting.
- R-6RJWV: The release payload source caches under `<state_dir>/payloads/v{version}-<12 hex of sha256(base_url)>/`, so
  versions and base URLs never share a cache.
- R-9ZC8J: Any `0.0.0` version with a prerelease counts as an unreleased development build, not only the exact sentinel.
- R-6BN6X: The public release keys are committed twice, in `RELEASE_KEY_RING` and as one `.pub` file per key beside
  `release_payloads.rs`, and a test keeps the two in agreement both ways.

**Testing**

- R-NK9MM: A CentOS Stream 9 container test covers provisioning onto a non-Ubuntu distribution, the one case the
  localhost provisioning tests on Ubuntu miss.
- R-V1DGV: The CentOS test pushes the release's musl-static `farhelm` for `x86_64-unknown-linux-musl`, checked by
  `scripts/check-static-elf.sh` first.
- R-SVF5R: RHEL-family hosts with SELinux enforcing are untested: the CentOS container runs under the Ubuntu runner's
  non-enforcing SELinux (accepted).

## Rules

### R-GDKME: The common remote route

enforced_by: review

### R-R0Y41: Streaming the binary

The `farhelm` binary is the one payload a host gets, and it goes through the same route constructor every other step
uses.

Why: sftp's own destination grammar reads an IPv6 literal or an `ssh://` URI as a different host than ssh does.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::remote_install_rejects_tampering_after_upload,
test:/crates/farhelm-helm/src/provisioning.rs::remote_upload_sweeps_orphaned_temporary_before_creating_nonce, review

### R-6TQR6: Upload progress evidence

Beyond R-AZHTV (provisioning transfers time out only on stalls): no second command runs while the upload is active.
Local writes into ssh are not progress evidence, including while the last buffered bytes drain to the host.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::transfer_capture_uses_remote_bytes_after_slow_setup,
test:/crates/farhelm-helm/src/provisioning.rs::remote_upload_launches_no_other_command_until_transfer_exits,
test:/crates/farhelm-helm/src/provisioning.rs::transfer_capture_stalls_after_input_and_progress_stream_close

### R-JSKTR: OS first

enforced_by: review

### R-M57EV: The runtime directory fallback

The fallback is `REMOTE_RUNTIME_PREFIX` in `crates/farhelm-helm/src/provisioning/backend.rs`, put in front of every
script provisioning sends over SSH, for ordinary and Tensorlake hosts alike. A runtime directory the login already set
is kept.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_backend.rs::remote_scripts_have_the_runtime_fallback_and_prepare_parses,
review

### R-928SP: Payload targets

Beyond R-WSXKJ (the supported targets, and no payload for an Intel Mac): Apple-silicon Macs select the existing
`farhelm-aarch64-apple-darwin.tar.gz` from either signed releases or staged payloads.

enforced_by: test:backend.rs::mac_reach_selects_darwin_payload,
test:backend.rs::mac_reach_refuses_intel_missing_commands_and_desktop_ownership,
test:assets.rs::farhelm_archive_for_maps_each_host_target_to_its_archive

### R-3VAC4: The system `stat` on a Mac

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::darwin_upload_ignores_path_stat, review

### R-BZWDM: The platform's own `stat`

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::remote_metadata_uses_the_hosts_native_stat

### R-0DYAA: Dedicated and shared directories

A dedicated directory converges on its mode with `install -d -m`, which changes the mode of an existing directory, and
that is the point.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::ensure_directories_leaves_existing_shared_directories_alone

### R-2TYD7: Status records

Beyond R-TXR86 (a step fails if its command ends without reporting its result, even when SSH reports success): the helm
wraps every remote setup command in a parent shell that prints `farhelm-command-status-v1 <tag> <status>` on stderr when
its child exits, and setup takes the result from the record with the command's fresh tag. A step that fails for a
missing or invalid record includes the transport status and host diagnostic.

Why: some SSH servers report zero even for a failed command.

enforced_by: test:backend.rs::remote_shell_uses_the_record_when_ssh_reports_zero,
test:backend.rs::remote_put_fails_when_ssh_hides_the_upload_error,
test:command_status.rs::only_complete_matching_records_supply_a_status

### R-6GT58: A signal beats the record

Such a signal can leave stdout incomplete even after the record arrives.

enforced_by: test:backend.rs::transport_failure_takes_precedence_over_a_recorded_status

### R-AY3TB: A finished hello ends the probe

enforced_by: review

### R-WSWT6: The command's stdout is untouched

The status record goes to stderr only. On SSH routes the helm strips stdout up to and including the start marker before
it reads command output, transfer size reports (R-6TQR6) or protocol frames. Local routes stay unmarked.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::setup_ignores_a_banner_before_hello_absence_and_command_output,
test:/crates/farhelm-helm/src/provisioning.rs::transfer_capture_uses_remote_bytes_after_slow_setup,
test:backend.rs::startup_output_is_private_on_upload_and_environment_failures, review

### R-689M8: Bounds that include the stop

Update's `systemctl --user restart` blocks for the stop (R-JDFW5), hence the extra 90 seconds.

enforced_by: review

### R-88BF2: Legacy helm-setup units

Beyond R-8FMG8 (provisioning treats a unit written by `farhelm helm setup` like any other): a
`farhelm-supervisor.service` beginning with that command's managed-by marker is replaced or removed under the ordinary
uninstall refusals.

enforced_by: review

### R-AVG5J: Update reloads the Mac job

Update removes the loaded registration with `bootout`, confirms it is absent and bootstraps the new plist.

Why: rewriting a plist alone would leave launchd's old loaded configuration in use.

enforced_by: test:macos.rs::refresh_boots_out_then_bootstraps_only_after_verified_absence

### R-W7X1E: Waiting for a booted-out job

The 75 seconds are measured by the wall clock from bootout: launchd's `ExitTimeOut` of 60 seconds (R-WV8T7) plus margin.

enforced_by: test:macos.rs::refresh_waits_for_a_booted_out_job_to_disappear_before_bootstrap,
test:macos.rs::stop_waits_for_a_booted_out_job_to_disappear_before_stopping_hosts,
test:macos.rs::a_job_that_never_disappears_fails_after_the_bounded_wait

### R-37XPM: No `launchctl disable`

enforced_by: review

### R-JYVAC: One action list for both service managers

enforced_by: test:plan.rs::mac_actions_are_explicit_and_linux_serialization_is_preserved

### R-E3TW5: launchd absence is proven, not assumed

Other command failures refuse rather than pass for an already stopped job.

enforced_by: test:macos.rs::inspection_distinguishes_absence_from_manager_and_protocol_failures

### R-CKS3J: The loaded plist path

Beyond R-8P7CR (the loaded plist must be the planned plist before setup replaces a loaded job or uninstall stops it):
the comparison uses the guards the Linux unit fragment gets (R-ESM6M, R-F8F56).

enforced_by: test:macos.rs::refresh_refuses_a_foreign_loaded_plist_before_mutation, review

### R-PTQC6: Uninstall's frozen paths

Every path is frozen from the same layout and overrides an install uses.

enforced_by: review

### R-VFTYR: The stop after the reload

After the reload systemd has forgotten the unit's `KillMode=process` (R-VN3V4) and uses its default `control-group`
(verified on a real user manager when uninstall was built). The stop then ends the supervisor and everything else in the
unit's group: the terminal hosts, the agent hosts and, on a host whose supervisor never ended it, the private tmux
server of an earlier release. The disable command may reload implicitly; the explicit reload after the file's removal
gives the same stop behavior on every retry, including one whose preceding stop failed.

enforced_by: review

### R-W9YGA: Ending the terminal and agent hosts

The one command ends agent hosts too (their sockets are in the state directory's `agents`). This covers an inactive
supervisor whose process-only policy left hosts alive before systemd forgot its removed unit. The command is the
installed `farhelm internal stop-terminal-hosts --state-dir <state dir>`, run with the binary the plan names, which is
still in place because the lib directory goes after this step.

enforced_by: test:/crates/farhelm/tests/provisioning_real.rs::uninstall_stop_ends_a_live_terminal_host

### R-D5CQS: When `stop-terminal-hosts` runs

The command's own contract has callers decide by whether `hosts` or `agents` exists, and judges what is there; it
refuses an entry that is not a real directory. Only both missing (an install from before terminal hosts, say) skips it:
a state directory with agent hosts and no `hosts` still runs the stop. A lookup of either that fails for any reason but
its absence fails the step before `stop-terminal-hosts` runs. Any status other than 0, including the 2 of a `farhelm`
from before the command, fails the step with the command's lines.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_stop_runs_the_host_stop_whenever_a_host_directory_exists,
test:/crates/farhelm-helm/src/provisioning.rs::a_failed_agents_lookup_fails_before_the_host_stop_runs

### R-9JSRZ: Cleaning up `hosts` and `agents`

The same cleanup applies to `hosts` and `agents`, each on its own. The command only notes a socket file it could not
remove. Removing the directory lets the retry after the lib directory's removal, which has no `farhelm` to run, find
neither and skip. Anything else in one (a file, a symlink, a directory), or a removal or listing that fails, fails the
step while the `farhelm` is still there. A `hosts` or `agents` whose `farhelm` is already gone, which only a removal
from outside uninstall leaves, fails the step with how to end the hosts by hand.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_stop_accepts_only_known_missing_hosts_diagnostics,
test:macos.rs::stop_retry_distinguishes_missing_hosts_from_a_denied_lookup, review

### R-2Y9Q9: The bound for `stop-terminal-hosts`

enforced_by: review

### R-F8F56: Home normalization

For every inspected path, the unit fragment included, the inspection walks from the resolved path toward the root to
find an ancestor that is the same folder (`-ef`) as the SSH login's resolved home. It replaces only that prefix with the
login home's spelling, and keeps the replacement only when both full paths name the same file (`-ef`); that final guard
matters for a non-recursive home bind with different nested mounts. An absent, empty, unresolvable or root home leaves
the resolved spelling unchanged, and so does an unavailable identity comparison or a failed same-file guard. No other
folder aliases are normalized. The guards of R-ESM6M and R-8QYT7 still compare the resulting paths as text, keeping the
refusals for shared unit folders, shared installs and hard-linked unit copies at a different path.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_accepts_home_alias_for_unit_binary_and_state,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_shared_unit_directory_alias,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_shared_install_alias,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_hard_linked_unit_elsewhere_in_home,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_keeps_old_behavior_when_home_is_unresolvable,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_does_not_respell_an_unverifiable_leaf

### R-YWXCQ: A symlinked lib directory

Beyond R-X4H7J: text comparisons cannot see a lib directory that is itself a symlink, since the binary resolves inside
the link's target, while `rm -rf` of the link removes only the link. So the inspection also reports, per path, whether
the path itself is a symlink (`[ -L ]`, which sees a dangling link too), and planning refuses a symlinked lib directory
before any other check of the inspection, the resolution check included, so that a dangling link gets the refusal that
points to Remove rather than "cannot tell where it leads". The removal command refuses a lib directory that became a
link after confirmation as a failed step.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_lib_directory_that_is_a_symlink,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_parses_symlink_flags_per_path

### R-83Q3Z: Both spellings of the state directory

Each path is respelled on its own, so the lib directory can come back in the home's spelling while the state directory
inside it keeps the alias spelling, because its same-file guard failed (below a nested mount the bind lacks, or for a
state directory that does not exist). The inspection therefore also reports each resolved path before normalization.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_state_inside_lib_in_mixed_spellings,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_home_aliased_state_inside_lib

### R-ETZKV: The same-folder test only refuses

The inspection reports, per path, whether its unnormalized resolution or a folder above it is the same folder (`-ef`) as
the lib directory. That catches the lib and the state reached through two binds of the home with a mount over a folder
above the lib visible through only one, where no spelling shows the containment and no mount lies inside the lib.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_state_reaching_lib_through_home_alias

### R-BTC91: The default state directory

enforced_by: review

### R-P734W: Deletion and the SSH route lock

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::remove_host_finishes_while_discovery_is_using_its_route,
review

### R-E7B3B: A probe keeps its row

enforced_by: review

### R-3YN10: Registration checks its destination

Deletion or retargeting can finish while discovery is away.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::remove_host_after_discovery_write_reports_the_missing_entry

### R-9BSK9: The marker does not outlive the insert

The setup run's later registration therefore converges on the row as before.

enforced_by: review

### R-S6Q48: Run admission rechecks the frozen route

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::tailscale_setup_plan_keeps_the_mode_and_refuses_a_stale_confirmation

### R-ZEAR5: The automatic update's sign-in

The listener tracks a pending check by host and connection incarnation, and observes settlement independently of the
bounded UI completion history. A successful check starts batch replanning through the listener's per-host attempt; it
can use a planning slot while the ordinary fleet scan is waiting on another host, and its admission starts the update
even while another host's automatic update holds the automatic run slot, beside that one and without a slot (R-5PK8W,
R-R4XDT). A failed check consumes that incarnation's automatic attempt. A new skew refusal advances the incarnation on
entry to that state or after an explicit interrupt; an identical background probe within that state keeps the previous
incarnation.

enforced_by:
test:tests/automatic_sign_in.rs::waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update,
test:tests/automatic_sign_in.rs::ready_setup_sign_in_resumes_while_another_hosts_probe_is_held,
test:tests/automatic_sign_in.rs::cancelling_an_automatic_setup_question_waits_for_a_new_incarnation,
test:tests/automatic_sign_in.rs::automatic_admission_declines_when_skew_gives_way_to_sign_in_needed,
test:tests/automatic_sign_in.rs::an_answered_sign_in_updates_beside_a_running_automatic_update_without_a_shared_slot

### R-P94FS: Opting out releases automatic checks

The opt-out commit releases auto-only checks even if the fleet watch coalesces a re-enable. The listener also releases
its interest when a host loses eligibility or the listener stops. A manual reply still being prepared can start a fresh
check if the automatic one was released.

enforced_by: test:tests/automatic_sign_in.rs::opt_out_cancels_only_automatic_checks_and_leaves_the_connection_eligible,
test:tests/automatic_sign_in.rs::off_and_on_while_the_scan_is_held_releases_the_old_question,
test:tests/automatic_sign_in.rs::manual_reply_replaces_a_question_released_after_prepare,
test:tests/automatic_sign_in.rs::stopping_the_listener_cancels_its_automatic_setup_question

### R-RTNHX: An explicit run takes over a shared check

The reservation holds even if Ready arrives before the explicit reply, and the question gains manual ownership when the
pending reply is published. A fresh automatic attempt waits for the explicit run to settle or for 30 seconds without a
confirmation; that expiry wakes the ordinary fleet scan. If the explicit run was an Uninstall and failed, the host stays
skipped (R-39HEM). A failed shared check still consumes the automatic attempt for that connection.

enforced_by: test:tests/automatic_sign_in.rs::manual_update_uses_a_shared_answer_before_automatic_update,
test:tests/automatic_sign_in.rs::a_shared_uninstall_answer_defers_automatic_update_until_expiry,
test:tests/automatic_sign_in.rs::a_failed_uninstall_after_a_shared_answer_keeps_automatic_updates_away

### R-6V7AK: A devbuild never updates hosts on its own

With the devbuild flag set, the seed comes after the migration because a `false` seeded before it would be cleared by it
(R-4VKET).

Why: a devbuild must never update shared hosts on its own.

enforced_by: test:/crates/farhelm-helm/src/lib.rs::devbuild_startup_only_seeds_an_unset_remote_update_choice

### R-F5RFS: The floor check stays in Update

enforced_by: review

### R-QCMT2: The snapshot preparer's wiring

Production constructs a narrow `SnapshotPreparer` before starting the connection manager.

enforced_by: review

### R-GYNR5: A one-shot backend per preparer operation

That covers inspection and uploads too.

enforced_by: review

### R-16YFG: No release mirror

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::production_payloads_selects_by_payload_selection_and_release_build,
review

### R-6RJWV: The payload cache key

The downloading source is `ReleasePayloadSource` in `crates/farhelm-helm/src/provisioning/release_payloads.rs`. It
caches one release's assets, their extracted binaries and the signed checksum file in that directory: keyed by version
so an upgraded helm never reuses the previous release's binaries, and by base URL so a test server can neither read nor
poison what the real release wrote.

enforced_by: test:release_payloads.rs::the_cache_directory_is_keyed_by_version_and_base_url

### R-9ZC8J: What counts as unreleased

The test is `is_development_build` in `crates/farhelm-proto/src/version.rs`.

enforced_by: review

### R-6BN6X: The key files and the built-in ring agree

The files are `farhelm-release.pub` and `farhelm-release-backup.pub`.

enforced_by: test:release_payloads.rs::the_built_in_key_ring_matches_the_committed_key_files

### R-NK9MM: Provisioning onto another distribution

The container stands in for a host that is not the CI runner. `scripts/test-provision-centos.sh` runs it.

Why: provisioning accepts any Linux host with a usable systemd user manager, but every provisioning integration test
dials `localhost`, and both CI and the release gate run on Ubuntu, so installing onto another distribution had no
coverage.

enforced_by: check:/scripts/test-provision-centos.sh

### R-V1DGV: The CentOS test pushes the shipped artifact

That is what a release publishes and the helm pushes to a host.

Why: the workspace's glibc debug binary cannot exec on CentOS 9's older glibc, and this makes it the one test of the
artifacts users actually receive on a machine that did not build them.

enforced_by: check:/scripts/test-provision-centos.sh, check:/scripts/check-static-elf.sh

### R-SVF5R: SELinux enforcing is untested

enforced_by: review
