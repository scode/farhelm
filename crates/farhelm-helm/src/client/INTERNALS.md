# Reaching supervisors: internals

Rules for changing the client itself: why it shells out to ssh, how commands are layered, how the stderr relay and the
attempt diagnostics own the ssh child, how sign-in keeps its answers private, how Tailscale masters are named, found and
retired, and how the writer queues are shaped.

## Summary

**Transport choices**

- R-Q6J97: No SSH library replaces the system `ssh` binary: only the real binary honors the user's config fully.
- R-Y082R: The remote-command constructor builds argv layers, quoting once per parsing shell.
- R-N62D5: The outer remote login shell prints the stdout start marker split across `printf` arguments, then runs
  `exec`. The helm strips the prefix through the marker before command capture or protocol framing.
- R-YAGP2: The child-process connection owns stderr drainage, the connected marker and exit diagnostics for SSH and
  Podman exec, so local Podman uses a process pipe.

**The stderr relay and the ssh child**

- R-S0XTZ: For failed attempts the relay keeps the newest two stderr lines (512 raw bytes each, partial line included)
  and keeps observing after the log budget; exact connected markers are excluded.
- R-TJX56: An early transport close while waiting for hello or final setup gets one two-second allowance, inside the
  20-second attempt budget, to see the exit and drain stderr; expiry adds no cleanup wait.
- R-X35DS: Only the read half and the attempt diagnostics own the ssh child; dropping the last owner aborts stderr
  drainage and kills the child, so nothing keeps a cancelled connection alive.

**Sign-in**

- R-TEF1W: A lock on OpenSSH's expanded control path serializes sign-ins for aliases sharing that master.
- R-1CMJN: The askpass helper reaches a 0600 socket in a private per-attempt directory; each prompt gets a fresh reply
  id, and the answer passes once, in memory, to the helper's stdout.
- R-9242Z: For a failed interactive SSH sign-in (host connections, Add host, Setup, Update, or Uninstall preflights, and
  a container host's address change (R-S6JK2)), show interactive SSH's error text and exit status in the local GUI (and
  Copy where offered) even after the first question. Use the same bounds and escaping as for other SSH errors. Keep
  post-question output out of logs (including automatic-update failure logs), persistent state, and agent replies.
- R-W88EW: On cancel the sign-in process group is killed before the helper's connection closes; a security-key notice
  ends when its helper exits.

**Tailscale masters**

- R-8MSQJ: Tailscale supervisor and provisioning masters have distinct names built from the address, the advertised keys
  and the network path; a prepared command keeps its trust snapshot, and a key or route change gets a new master.
- R-NT5TW: Tailscale masters live in a short private OS-allocated socket directory whose basename the helm records with
  the key snapshots and checks on every reuse.
- R-725N9: Retirement checks only the recorded directory and the exact legacy one, asks published masters to exit, and
  removes a checked directory only when it is empty.
- R-ZX0VF: A Tailscale mode edit parks the host actor and releases the old route's masters before committing, and
  invalidates that route's unused Podman place claim and in-flight probe.
- R-YJA56: Retarget and Remove release the former destination's masters after committing, unless another registered
  Tailscale host uses that destination.
- R-32GA6: An edit reserves the destination's private files before writing; cleanup checks again for a replacement
  host's registration before clearing pins.
- R-XRANJ: Discovery and place checks started before an edit can still use the old path; retiring that work is best
  effort (known gap).
- R-SC3MG: Pin cleanup retries removing an empty private directory after the masters exit, and keeps its basename if the
  directory survives.

**Writer queues and closing**

- R-YRG4X: Writer queues differ by direction: helm to supervisor is one 64-frame FIFO with heartbeats first and four
  shared upload and relay permits; supervisor to helm is strict priority, ordinary, then bulk.
- R-WNJAK: The supervisor's bulk queue and the helm's download receiver hold `ceil(window / chunk) + 1` frames (129).
- R-01V2W: The closing cancellation also interrupts a frame mid-write; frame synchronization does not justify keeping
  the transport.

## Rules

### R-Q6J97: The system ssh binary, not a library

The transport and provisioning ride the user's keys, agent and config (R-6DKB4), apart from Tensorlake's identity
policy, and only the real ssh binary honors the user's ssh config fully (ProxyJump, Match blocks, the agent that
authenticates, ControlMaster). An SSH library with partial config support would quietly break that promise, so none
replaces the binary.

enforced_by: review

### R-Y082R: Quoting once per shell

The constructor builds argv layers with quoting applied once per parsing shell.

enforced_by: test:/crates/farhelm-helm/src/access.rs::local_and_nested_exec_preserve_each_argv_layer,
test:/crates/farhelm-helm/src/ssh.rs::shell_quote_always_uses_single_quotes

### R-N62D5: Where command output starts

Splitting the marker across arguments keeps an echo of the command from matching. Using `exec` preserves the exit status
without leaving a shell around a long-lived proxy. Skipped bytes don't count against the command's capture limit. The
marker shows that startup files finished. A job they left running can still write after it.

enforced_by: test:/crates/farhelm-helm/src/ssh/startup_banner.rs::only_running_the_command_prints_its_marker,
test:/crates/farhelm-helm/src/ssh/startup_banner.rs::only_the_first_complete_marker_starts_the_payload,
test:/crates/farhelm-helm/src/ssh/startup_banner.rs::the_skip_budget_counts_only_the_banner,
test:/crates/farhelm-helm/src/access.rs::only_ssh_routes_mark_the_outer_command,
test:/crates/farhelm-helm/src/access.rs::local_and_nested_exec_preserve_each_argv_layer

### R-YAGP2: One child-process connection

The child-process connection owns stderr drainage, the connected marker and exit diagnostics for SSH and for local and
remote Podman exec. Local Podman therefore uses a process pipe, even though the ordinary local host uses its Unix socket
directly.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::local_container_exit_does_not_claim_an_ssh_failure, review

### R-S0XTZ: The failed attempt's stderr tail

For failed connection attempts the relay retains the newest two diagnostic lines, each capped at 512 raw bytes,
including a current unterminated segment. It continues observing markers and the tail after the logging budget (R-PY2WX)
is spent; exact connected markers are excluded from diagnostics.

enforced_by: test:/crates/farhelm-helm/src/transport.rs::stderr_tail_keeps_two_lines_including_the_current_partial,
test:/crates/farhelm-helm/src/transport.rs::observation_continues_after_the_warning_budget,
test:/crates/farhelm-helm/src/transport.rs::connected_marker_requires_exact_framing_and_survives_split_reads

### R-TJX56: One bounded settle allowance

The process and its stderr can finish independently. An early transport close while waiting for hello or final setup has
one two-second allowance to observe natural exit and drain final stderr, inside the same 20-second attempt budget; on
expiry the diagnostics are snapshotted immediately, with no further cleanup wait.

enforced_by: test:/crates/farhelm-helm/src/transport.rs::natural_exit_with_open_stderr_has_one_bounded_settle_allowance

### R-X35DS: Who owns the ssh child

The read half and the attempt diagnostics share ownership of the child, while historical observations own neither the
child nor the drainer. Dropping the last owner aborts stderr drainage and drops the kill-on-drop child; no detached
waiter can keep a cancelled connection alive.

enforced_by: test:/crates/farhelm-helm/src/transport.rs::retaining_observations_does_not_retain_the_child,
test:/crates/farhelm-helm/src/transport.rs::natural_exit_with_open_stderr_has_one_bounded_settle_allowance

### R-TEF1W: Sign-ins sharing a master are serialized

enforced_by: test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_second_sign_in_says_the_first_has_not_finished,
review

### R-1CMJN: The askpass rendezvous

Beyond R-9AFPY (sign-in answers go to SSH without being stored or logged) and R-REZPK: the helper reaches a 0600 socket
in a private per-attempt directory. The helm publishes pending question text and creates a fresh reply id for each
prompt. Replies carry the answer once, in memory, back to the helper's stdout.

enforced_by: review

### R-9242Z: Interactive SSH errors after a question

For a failed interactive SSH sign-in (host connections, Add host, Setup, Update, or Uninstall preflights, and a
container host's address change (R-S6JK2)), show interactive SSH's error text and exit status in the local GUI (and Copy
where offered) even after the first question. Use the same bounds and escaping as for other SSH errors. Keep
post-question output out of logs (including automatic-update failure logs), persistent state, and agent replies.

enforced_by:
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::setup_keeps_a_failed_final_check_alongside_the_ssh_exit,
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_browser_check_that_comes_to_nothing_waits_for_the_user, review

### R-W88EW: Cancel kills before closing the helper

The process group is killed before the helper's connection is closed on cancel. A security-key notice ends when its
helper exits.

Why: OpenSSH can treat a failed helper as an empty answer.

enforced_by:
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::cancellation_kills_the_owned_process_and_revokes_the_question,
review

### R-8MSQJ: Tailscale master names

Tailscale supervisor and provisioning ControlMasters use distinct names incorporating the address, the advertised keys
and the network path. A prepared command keeps its exact trust snapshot through a refresh, and a key or route change
gets a different master name.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::prepares_private_key_snapshots,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::all_shared_operations_keep_the_pinned_transport, review

### R-NT5TW: The private socket directory

A short private, OS-allocated socket directory keeps the master names within both platforms' Unix socket path limits.
The helm atomically records its basename with the destination's key snapshots so a restarted helm can find the masters.
Each reuse checks the basename and the directory's type, ownership and mode; a missing or invalid directory gets a new
allocation.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::reallocates_missing_or_non_private_socket_directory,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::rejects_malformed_control_directory_records

### R-725N9: What retirement touches

Retirement checks only the recorded directory and the exact legacy directory for that destination. It asks published
masters to exit and removes a checked directory only when it is empty.

enforced_by:
test:/crates/farhelm-helm/src/ssh/tailscale.rs::fresh_transport_retires_persisted_and_legacy_tailscale_masters,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::tailscale_teardown_finds_only_published_generations_for_the_destination

### R-ZX0VF: A mode edit releases the old route first

An explicit Tailscale mode edit parks the host actor and releases the masters for its old route before committing. The
write invalidates any unused Podman place claim and any in-flight probe for that route.

enforced_by: test:/crates/farhelm-helm/src/hosts.rs::tailscale_toggle_releases_the_old_route_before_writing,
test:/crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::tailscale_route_edit_retires_automatic_only_checks_and_preserves_manual_questions,
review

### R-YJA56: Retarget and Remove release after committing

Retarget and Remove release the former destination's masters after committing and withdrawing the old connection, when
no registered Tailscale host uses that destination.

enforced_by: test:/crates/farhelm-helm/src/hosts.rs::retarget_and_remove_retire_the_old_tailscale_route

### R-32GA6: Reserving the destination's files

The edit reserves the destination's private files before the write. A replacement host can register after the write and
prepares its files after the exit commands finish. Cleanup checks for that registration again before clearing pins.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::tailscale_file_publication_waits_for_retirement,
test:/crates/farhelm-helm/src/hosts.rs::retarget_and_remove_retire_the_old_tailscale_route

### R-XRANJ: Earlier work may use the old path

Known gap: earlier discovery and place checks can finish independently of the edit. An SSH command they already prepared
may still use its old path, so retirement of that work is best effort.

enforced_by: review

### R-SC3MG: Pin cleanup keeps a surviving directory findable

Pin cleanup retries removal of an empty private directory after the masters' exit. If the directory survives, cleanup
keeps its basename so a later retirement can find it.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::tailscale_pin_cleanup_retains_a_surviving_master_record

### R-YRG4X: Writer queues by direction

The writer queues deliberately differ by direction. Helm to supervisor: one 64-frame FIFO, with heartbeat selection
biased ahead of it; upload and relay data share four enqueue permits across the connection, held until each frame is
written. Supervisor to helm: priority (32 frames: upload and relay acknowledgements), ordinary (64 frames: terminal
output and control replies), then bulk (downloads and relay traffic), selected in that strict order.

enforced_by: test:/crates/farhelm-helm/src/client.rs::the_outbound_queue_blocks_at_capacity_and_drains_in_order,
test:/crates/farhelm-helm/src/client.rs::a_control_frame_does_not_queue_behind_a_whole_upload_burst, review

### R-WNJAK: Window-derived queue depths

The supervisor's bulk queue and the helm's download receiver use `ceil(window / chunk) + 1`: 129 frames, about 4 MiB of
full-sized payload.

enforced_by: review

### R-01V2W: Closing interrupts a frame mid-write

The closing cancellation of R-58HTW also interrupts a frame already being written: the connection is closing, so
preserving frame synchronization cannot justify retaining its transport until a live-peer stall timeout.

enforced_by: test:/crates/farhelm-helm/src/client.rs::dropping_the_last_client_interrupts_an_in_progress_write
