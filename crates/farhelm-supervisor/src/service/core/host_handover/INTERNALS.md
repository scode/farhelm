# Terminals across supervisor restarts: internals

Rules for changing how a supervisor hands its terminal hosts to the next one: the orderly stop's checkpoints, how reload
finds each host row's host again, re-adoption of hosts that could not be used, and the startup reclaim of orphaned hosts
(`crates/farhelm-supervisor/src/service/core/host_reclaim.rs`). What a running host promises is the hosts module's
contract; how Restart replaces a host is `crates/farhelm-supervisor/src/service/core/host_launch`.

## Summary

**The orderly stop**

- R-1W9X6: An orderly stop asks for checkpoints of hosts with at least 1 MiB of processed output since their latest
  snapshot (clamped for small journals, R-QHD55), under one 10 s deadline beside the output clients' 10 s; a checkpoint
  that does not happen is R-R8EQG's.
- R-B7V6X: The stop's own encodes use at most half the cores (at least one), admitted largest output tail first;
  automatic encodes do not count against those slots.
- R-KVAFC: Hosts below the stop threshold take no slot and close at once; the runtime re-checks the threshold when it
  handles the request; a deliberate skip logs at debug and counts as success.
- R-QHD55: The stop's skip threshold counts only processed output bytes, is separate from the automatic threshold, and
  is clamped to a quarter of a smaller host's journal cap.
- R-J3ZF5: Each checkpoint encode is of the whole terminal.
- R-1YFQW: The stop closes each runtime once its checkpoint settles or the deadline passes; closing cancels running
  encodes within about 1 ms, and the stop waits for all encodes to end.
- R-MMB7S: Once the stop gathers its host terminals nothing publishes a host runtime: a late-ready create publishes a
  placeholder and keeps its row and record; a re-adoption stops its runtime.
- R-CTVCG: After the pending-hold wait the stop closes every host terminal in the map again, waiting up to 1 s for
  encodes; a runtime cancels its encodes whenever it ends.
- R-V09Y6: Closing right after the checkpoint limits unacted-on "delivered" output to what the host already wrote, which
  the next supervisor replays without side effects.

**Reload**

- R-6Y2Q9: A starting supervisor reloads sessions only after holding its state directory and opening and checking its
  database; an unreadable database refuses before any host is contacted.
- R-5ZC3K: The reload scan takes over the hosts it reaches, so a supervisor without its state directory's claim scans
  nothing.
- R-PJ6RK: Reload checks later launches of either kind newest first, skipping only gone launches. Move the row only to
  an adoptable host tagged for that launch and the row's current agent (R-6F34G). Otherwise stop there without taking an
  older host (R-6EKEX). With none left, match by tag, else by the row's address or its own generation's record. Every
  adoption requires the same agent. Keep a placeholder at another terminal agent's socket even at the row's generation.
  A chat record there never names the row's host. Without an address judge it like a later chat. If the chat may remain,
  adopt nothing. Keep a unique terminal claiming the same launch only for confirmed Delete and for an in-place Replace
  with consent to stop the agent whatever its state. Refuse ended-agent Delete before settling (detail).
- R-X4F82: An earlier host at the row's `terminal_address` is the row's own only when tagged for that session and its
  current agent (R-6F34G).
- R-PQ01D: A host found at reload is adopted as recovered (snapshot restored, tail replayed under the replay policy); an
  unconfirmed launch found by tag is confirmed with its socket name.
- R-HR1TV: A host row's host is absent only when no live host carries its tag and its named socket is unserved or
  missing, or when the launch reached no host on this boot.
- R-T4JF9: `serve`'s second reload keeps the constructor's terminals, skips their sockets and gone ones, runs under
  re-adoption's lock, and leaves unclaimed hosts alone except superseded ones.
- R-NCAFY: An empty tab socket drops the tab only after its record is settled like a retried create's; a host that comes
  up is adopted, and an unsettleable start leaves a placeholder.
- R-5W1TM: Across restarts the second reload keeps constructor tab runtimes, unavailable tabs whose reason may pass are
  retried, and orphan tab records go to the startup reclaim (list in detail).
- R-T57RJ: Release a host row's spare-checkout claim at startup only if it has no terminal, no socket file left at its
  named path unless found gone, and no other agent it stands for that may still run.

**Re-adoption**

- R-V5YFE: The ticker forwards a passing unavailability notice to the re-adoption task at once, and a Restart's
  republication wakes retries parked while the session was off the map.
- R-S1W5K: One host's re-adoption try takes the lifecycle claim without waiting, re-checks the handle and generation,
  looks only at the handle's socket, and never installs after an orderly stop began. Another agent claiming this launch
  makes it unconfirmed in memory. Directory recovery keeps the same fences over many sessions and waits out held Restart
  rows. Count the old terminal as held even after publication until its runtime lets go (detail).
- R-HVSQB: Do not retry adoption for a reason that rules out another attempt in this supervisor, including another
  protocol version, snapshot format or tag, an unreadable launch record or a replacement process. A failed try's new
  reason can stop retries. Keep rechecking a known socket whose directory could not be scanned, even when fixing the
  directory needs intervention (R-WQRM7).
- R-3EY1R: A Delete that aborts an unavailable runtime without finishing may leave it eligible for re-adoption. Delete's
  retry then acts through the replacement runtime.
- R-NN9S9: A tab re-adoption checks the cell still holds that exact tab handle with no failed close; a tab runtime that
  ran keeps its stamp, scope, stable number and adopted process through retries, a startup placeholder learns its stamp,
  scope and stable number from the tag, and an `Unidentified`, `UnreadableTag` or `UnreadableTabRecord` startup
  placeholder is never retried (details in detail).
- R-DK22X: A missing agent socket during re-adoption keeps the unavailable handle while the pinned host or child is not
  confirmed gone, so Delete can still use those identities.

**The startup reclaim**

- R-AVBFC: The startup reclaim is the approved start-up sweep for orphaned terminal hosts (beside reload's
  superseded-host ending R-SC37A and deleted-session Restart retry R-TTSY5): it shuts down readable live hosts whose tag
  names no known session or tab, and removes sockets of hosts that are gone (limits in R-0S6R5, R-SZKEH, R-XA5BZ and
  R-JWCYN).
- R-S3JXN: A session is known if the store has a row or create reservation for it or a host launch record is named for
  it; a tab is known if a runtime of its session holds it or a tab record names it.
- R-0S6R5: An orphan is a readable host whose tag names no known session, or the host of a tab of a known session that
  is not known; only orphans are ended.
- R-SZKEH: The reclaim leaves every agent or known-tab host of a known session, held or not and of any generation, and
  never contacts what the session map holds; a pending Restart scope cleanup's launch record and socket are the startup
  retry's (R-3QJK3).
- R-XA5BZ: Nothing is reclaimed when the socket directory has a refused shape, the store is unreadable or empty, or the
  launch directory cannot be listed whole (list in detail).
- R-BJ60B: Launch records of record-only sessions are settled like a retried create's; if nothing serves the socket
  then, the socket file and record are removed. Only regular files are read as records.
- R-6WJ4G: The record of a known session's tab that reload dropped as gone is settled and removed once nothing serves
  its socket; anything there is left for the next reload.
- R-JWCYN: The reclaim then scans the socket directory, skipping recorded and session-map sockets: a live orphan is
  ended and every unserved socket removed after a re-check.
- R-0P9V7: Only an orphan's host is ended, through the runtime its adoption made (`Shutdown`, else the verified signal
  to the pinned process); descendants are not hunted.
- R-ZBTJ4: The reclaim runs once per start, only in `serve`, after the second reload and before the socket is bound,
  holding the spawn fence exclusively for its scan and removals.
- R-4445Z: An ordinary start's reclaim costs a launch-directory listing and a scan that contacts no socket; each stale
  socket costs the refusal window twice.

## Rules

### R-1W9X6: Which hosts the stop checkpoints

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_orderly_stop_skips_small_tails_before_waiting_for_a_slot,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_orderly_restart_keeps_a_host_agent_running_with_its_screen, review

### R-B7V6X: The stop's encode slots

Automatic encodes already running, or started by a runtime still waiting for a slot, are not counted against the slots.

Why: those that finish save the most replay while leaving room for the update or desktop app.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_handover.rs::exit_checkpoints_use_half_the_cores_with_at_least_one_slot,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_orderly_stop_admits_largest_tails_first_with_one_slot

### R-KVAFC: Small tails are skipped

The runtime checks the threshold again because an automatic checkpoint can finish after the gather.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_orderly_stop_skips_small_tails_before_waiting_for_a_slot

### R-QHD55: What the skip threshold counts

Resizes and output journaled but not yet read do not count.

enforced_by: review

### R-J3ZF5: Whole-terminal encodes

The recovery and checkpoint costs are measured for whole-terminal encodes.

enforced_by: review

### R-1YFQW: Closing runtimes ends their encodes

Every host terminal in the map is closed, including those already ended, since one may still be settling an encode. The
encoder looks at its cancel between rows and gives up keeping nothing.

Why: an encode runs on tokio's blocking pool, which the runtime waits for as it drops; cancelling keeps the process's
exit, and the release of its state directory's claim, within the deadline.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_orderly_stop_ends_its_encodes_before_its_runtime_drops

### R-MMB7S: Nothing is published once the stop gathers

The placeholder create's row and launch record are kept for the next supervisor.

enforced_by:
test:crates/farhelm/tests/e2e/host_restarts.rs::a_create_published_after_the_stop_began_is_closed_not_installed,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_of_a_midlife_runtime_cannot_install_after_a_stop

### R-CTVCG: The stop's second close

A runtime also cancels its encodes when the process's tokio runtime drops its task (which it does before waiting for the
blocking pool), so a stop that could not take the session map's lock in time still exits within one encode's look at its
cancel. The one-second grace is `ENCODE_END_GRACE`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_runtime_dropped_with_its_tokio_runtime_cancels_its_encode

### R-V09Y6: The delivery ambiguity at a stop

Output after the close is unseen by the stopping supervisor, and its queries are answered by the next supervisor. A
crash or a kill leaves each host its latest checkpoint and the tail after it, the same way.

enforced_by: review

### R-6Y2Q9: Reload waits for the state directory and the database

enforced_by: review

### R-5ZC3K: No claim, no scan

Its host rows are unavailable to such a supervisor.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_without_the_state_dir_claim_reconciles_nothing_durably,
review

### R-PJ6RK: Matching host rows to hosts

Reload scans the socket directory (discovery). Look up a launch by session and generation alone (R-SS40A). Adopting the
host, including on retry, also requires the same agent ID in the tag and row, or none in either (R-6F34G). If the only
host claiming the row's generation names another agent, keep a placeholder at its socket and take no earlier host.
Without a launch record this can be the only way Delete or an in-place Replace will find it.

A row moved to a later launch is left as a Restart leaves it before its confirmation, so the reload confirms it like any
unconfirmed launch. Its terminal host is adopted before the row is moved, because a moved row hides from later starts
that the launch was a later one. If the newest later launch that is not gone cannot be read or adopted, the row is not
moved, and no older host is taken for it, even when an older later launch or the row's own launch is live (R-6EKEX). The
same goes for a move that cannot be stored. Re-adoption of one host does not move a row, so such a host is adopted only
by the next supervisor start, even if it becomes readable earlier (accepted, R-XJFA6). Recovery of an unreadable launch
directory does move rows (R-WQRM7).

Pass over another agent's later launch only once its host is gone and its starter has ended. A chat launch always
belongs to another agent. Restart with cannot change the kind (R-VE4WN) and an in-place Replace assigns a new ID
(R-6F34G). Even at the row's generation, a chat record left by an undone start never names the row's host. Follow the
row's address if present. Without one, judge that chat like a later launch. If gone, match the terminal as usual,
including the earlier search when eligible (R-HQJ57). Otherwise keep the session unknown (R-6EKEX).

Check a later chat, or one at the row's generation with no saved address, even if the scan found a terminal claiming the
same launch. Until the chat is known gone, adopt neither host, even if the terminal tag matches. Keep a non-retryable
placeholder at the terminal's socket for verification and cleanup (R-DMQQK). Without a terminal keep no handle.
Duplicate terminals remain an error (R-SS40A). The terminal's exit says nothing about the unconfirmed chat, so refuse a
Delete requiring an ended agent before settling any start (R-JTD92). A Delete allowed to stop the agent still checks for
tabs when required (R-NNGTQ).

An in-place Replace with consent to stop the agent whatever its state must check and end both the chat and the unique
terminal claiming the same launch (R-FWBYQ). Two terminals claiming one launch refuse an in-place Replace before
settlement at every level of consent.

enforced_by: test:crates/farhelm/tests/e2e/host_restarts.rs::an_unconfirmed_host_launch_is_found_by_its_tag,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_ends_both_hosts_claiming_one_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_refuses_two_terminals_claiming_one_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_ends_another_agents_unrecorded_terminal,
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_agent_restarted_after_the_restored_backup_is_found,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restored_backups_own_live_host_gives_way_to_the_newer_one,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_newest_later_terminal_launch_that_is_not_gone_decides,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_newest_surviving_terminal_decides_whose_agent_runs,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::another_terminal_agent_blocks_recovery_until_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_never_takes_another_agents_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_terminal_launch_that_cannot_be_recorded_is_found_at_the_next_start,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_gone_later_chat_leaves_the_terminal_session_as_it_is,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_chat_keeps_a_terminal_session_unknown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_terminal_cannot_hide_a_chat_at_the_same_launch,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_recovery_looks_past_only_gone_chats,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_terminal_address_takes_precedence_over_the_chat_record_an_undo_kept,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_gone_chat_record_allows_terminal_restart_and_delete,
review

### R-X4F82: An earlier generation at the row's address

Why: only a confirmation writes `terminal_address`, a Restart empties it, and a Restart that failed definitively puts
back the `terminal_address` of the host that stays the session's terminal. Its generation can lag the row's, but the tag
must still identify the same agent (R-30NDZ, R-6F34G).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_handover.rs::an_earlier_agent_of_the_same_session_is_a_cleanup_candidate,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::reload_rejects_another_agent_at_the_saved_terminal_address,
review

### R-PQ01D: Hosts found at reload are adopted

The adopted host is taken as a found terminal is.

enforced_by:
test:crates/farhelm/tests/e2e/host_restarts.rs::a_crash_recovers_a_host_terminal_from_its_snapshot_and_tail,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_unconfirmed_host_launch_is_found_by_its_tag

### R-HR1TV: When a host row's host is absent

Socket names are drawn fresh per launch. An unconfirmed launch with no launch record never reached a host, or did so on
an earlier boot (R-CKFZJ). When no live host carries the row's tag and the file of the socket it names is missing, the
host is absent without a search for its process: once a host has bound its socket, only removal from outside takes the
file away while it runs, which is outside every guarantee (R-EQ4P1). A start its supervisor did not finish may not have
bound its socket yet, and for the row's own launch this check does not look for one (accepted:
`CONTRACT/durability-and-upgrades.md`, R-XJFA6; for tabs: R-NCAFY). The session of an absent host is reconciled as a
vanished terminal's. R-HQRVS's process search belongs to connecting to a socket and to removing a gone one's file
(R-T7MEZ).

enforced_by: test:crates/farhelm/tests/e2e/host_restarts.rs::a_killed_host_is_absent_and_its_session_recorded_as_exited

### R-T4JF9: `serve`'s second reload

The second reload also keeps why a session's status is unknown and which sessions' tab records could not be listed.
Socket names are never reused. The superseded agent terminal hosts of restarts are R-SC37A's.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:crates/farhelm/tests/e2e/host_tabs.rs::serve_keeps_held_tab_runtimes_without_contacting_their_hosts, review

### R-NCAFY: Settling an interrupted tab start

The record is settled as a retried create settles its own: the first stage waited for, then ended with the verified
signal; the socket looked at again while a forked second stage may still bind it. This is because a start its supervisor
did not finish has its spec and may still bring the host up, during the scan or after it. Cost: nothing much for a first
stage long gone and a missing socket file; the client's three-second refusal window for a socket file a killed host
left; at worst, for a first stage that never finishes, about twenty seconds normally (its five-second wait, the verified
signal's graces, a forked second stage's five-second wait), up to about forty seconds when process-table reads stall
(R-2BBXB) and up to about forty-eight seconds including the connect refusal window. Every record is settled at once, so
a reload pays only the slowest.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::an_interrupted_tab_start_is_settled_and_adopted_at_restart

### R-5W1TM: Tabs across restarts

- `serve`'s second reload keeps the constructor's tab runtimes, and its scan for agent hosts skips their sockets.
- Tab placeholders whose reason may pass, and tab runtimes that become unavailable, are retried while the supervisor
  runs, by the same re-adoption task as agent terminals.
- Tab records of sessions the store does not hold are left to the startup reclaim, and so is the record of a tab dropped
  as gone.
- The orderly stop checkpoints and closes the tab runtimes together with the agents'.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::serve_keeps_held_tab_runtimes_without_contacting_their_hosts,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_recovers_a_tab_without_resetting_its_metadata_or_count,
test:crates/farhelm/tests/e2e/host_reclaim.rs::an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart

### R-T57RJ: Spare-checkout claims at startup

The spare-checkout claims at startup read a host row's terminal and, for a host row with no terminal, whether a socket
file is still at the path the row (or its launch record) names and was not found gone by the reload. Keep the claim even
without either if the session stands for another agent that may still run (R-6EKEX).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::spare_claims_read_a_host_rows_own_host,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_later_chat_protects_the_terminal_sessions_checkout

### R-V5YFE: Waking re-adoption

The ticker does not wait for its ordinary tick.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_recovers_a_midlife_timeout_on_the_liveness_wake,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_republication_wakes_a_tab_after_the_restart_window

### R-S1W5K: One re-adoption try

A busy session is tried later. The try checks that the entry still holds that very handle for the same launch generation
and that no orderly stop has begun. The socket's tag must name the session's launch or, as at startup, an earlier one of
its agent's. The outcome is swapped in under the session map after checking again, keeping the entry's run and session
cells with one exception. If another agent claims the row's generation, use a fresh `Launching` cell as on reload
(R-6EKEX). An observer of the old entry must not restore an exit that could let Delete stop that agent without consent.
Leave the stored row alone.

An adopted host confirms a launch or stop request as reload would for a child the host reports alive. A runtime the try
made but does not install is stopped, leaving the host as it was. An orderly stop sets a flag under the session map as
it gathers the host terminals it closes, after which no try installs a runtime.

Launch-directory recovery (R-WQRM7) claims each session without waiting, even for tabs alone. A busy session waits for
the next try. It takes `host_adoption`, then exclusive `host_scan` before reading which sockets the supervisor holds, so
it cannot take over a host started meanwhile. While Restart holds a row, recovery scans nothing and tries later.
Publication puts the tabs back but the old main terminal may still own its connection. Count its socket among the held
terminals from the time the entry leaves the map through the old runtime's shutdown or abort, so even a chat Restart
following a bad record cannot take that connection over (R-K6QFQ). Under the session map recovery checks again before
installing each session or tab that no stop has begun and nothing replaced or adopted it meanwhile. It stops any runtime
it does not install, leaving the host alone. It settles no reservation, ends no superseded host and sweeps nothing
(R-7NVTN).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_leaves_a_repaired_host_after_stop,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_spares_the_terminal_another_restart_keeps_for_undo,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::unread_tabs_preserve_opens_and_closes_across_busy_retries,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::launch_directory_recovery_moves_only_the_unknown_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_readoption_that_loses_its_fence_installs_nothing,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_and_delete_check_the_recorded_placeholders_agent,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_of_a_midlife_runtime_cannot_install_after_a_stop,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_a_new_runtime_that_became_unavailable_before_install

### R-HVSQB: Reasons that will not pass

Reasons that stop retries include another protocol version, snapshot format or tag, an unreadable launch record and a
different process answering for an adopted terminal (R-NJAEC). A failed try leaves a placeholder with its new reason. A
refused socket directory alone does not stop retries of a known socket (R-WQRM7).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unsafe_folder_marks_main_and_tab_refusals_until_repair,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_leaves_a_nonpassing_midlife_reason_alone

### R-3EY1R: Delete racing re-adoption

enforced_by: review

### R-NN9S9: Re-adopting a tab

A failed close belongs to the reap. A tab runtime that ran keeps its creation stamp, scope and stable number through
retry outcomes, while a startup placeholder learns all three from the recovered host's tag (a version 1 tag has no
number). Failed tab retries keep the earlier runtime's adopted process through every placeholder. A tab found gone gets
a gone handle carrying that process, so the normal reap confirms that process ended and removes the launch record before
forgetting the tab. A startup tab whose interrupted start could not be settled and left an `Unidentified` placeholder is
final and not retried, as is one whose record (`UnreadableTabRecord`) or whose host's tag (`UnreadableTag`) could not be
read.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_of_a_tab_obeys_the_cell_and_stop_fences,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_leaves_an_end_failed_tab_to_the_reap,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_leaves_a_tab_with_a_checked_exit_to_the_reap,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_learns_a_tab_placeholders_tag_and_keeps_known_metadata_on_failure,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_of_a_gone_tab_keeps_its_adopted_process

### R-DK22X: A missing socket keeps the pins

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_agent_process_pins_when_its_socket_disappears

### R-AVBFC: The approved start-up sweep of orphaned terminal hosts

The maintainer approved this start-up reclaim of orphaned terminal hosts ("Approve startup reclaim") under R-7NVTN
(distinct from reload's ending of superseded agent terminal hosts, R-SC37A, and the startup retry of deleted-session
Restart cleanups, R-TTSY5). The program of a host it shuts down gets the terminal's hangup. Agent hosts have their own
approved reclaim, which mirrors this one (R-45HRB).

Why: cleanup on quit cannot cover this case: a host outlives the supervisor that started it on purpose, so no quit is
the moment it should end; and the tag a host carries already says which session and tab it is for, so telling an
abandoned host from a live owner's needs no new machinery.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::unrecorded_orphans_are_ended_and_a_stale_socket_removed_at_start

### R-S3JXN: What the reclaim counts as known

A row or create reservation counts in whatever state: a create claims its reservation first, and a retry of it finds its
host by the tag. Launch records are counted by file name, so a record that cannot be read counts too.

Why: records live beside the database, so a database that is removed, replaced or restored from an older copy costs no
running terminal.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_recorded_host_of_a_session_missing_from_the_database_is_left,
test:crates/farhelm/tests/e2e/host_reclaim.rs::hosts_of_known_sessions_and_unreadable_hosts_are_left_at_start

### R-0S6R5: Orphans

An orphan's host is shut down and its program gets the terminal's hangup; nothing else of it is looked for (R-0P9V7). A
host this build cannot read is never an orphan (R-3PDFZ). When nothing is done at all is R-XA5BZ; which sockets and
records are removed is R-BJ60B, R-6WJ4G and R-JWCYN.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::unrecorded_orphans_are_ended_and_a_stale_socket_removed_at_start,
test:crates/farhelm/tests/e2e/host_reclaim.rs::an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart

### R-SZKEH: What the reclaim leaves

Everything that is not an orphan is left, and so are the launch record and socket of a generation whose Restart scope
cleanup is pending, which are the startup retry's (R-3QJK3). A superseded agent terminal host of an existing session is
the reload's to end (R-SC37A), before the reclaim runs. A terminal on the session map, runtime or startup placeholder,
is never contacted. Agent hosts are in a socket directory of their own, which this reclaim never scans (R-45HRB).

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::hosts_of_known_sessions_and_unreadable_hosts_are_left_at_start,
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_placeholders_socket_is_never_contacted

### R-XA5BZ: When nothing is reclaimed

Nothing at all is reclaimed when:

- the socket directory is in a shape the supervisor refuses (a symlink, another owner, a looser mode: a host reached
  through it may be another installation's);
- the store cannot be read;
- the store has no session and no reservation (at every start while that holds, as after a database went missing);
- the launch directory cannot be listed whole.

A missing launch directory holds no records and does not block the reclaim, but one that cannot be opened, or whose
listing stops partway, leaves records unseen whose sessions and tabs would then look unknown. The agent-host reclaim
(R-45HRB) stops for the same store and launch-directory reasons; its own further limits are R-45HRB's.

enforced_by: test:crates/farhelm/tests/e2e/host_reclaim.rs::a_symlinked_socket_directory_is_never_reclaimed_through,
test:crates/farhelm/tests/e2e/host_reclaim.rs::nothing_is_reclaimed_for_a_missing_or_empty_database,
test:crates/farhelm/tests/e2e/host_reclaim.rs::a_launch_directory_not_listed_whole_reclaims_nothing

### R-BJ60B: Settling record-only sessions' launch records

The recorded first stage is waited for, then ended with the verified signal, and the socket is looked at again while a
forked second stage may still bind it, so a start a crashed supervisor left half done cannot bring its host up after the
reclaim looked. A host that answers is left.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::an_interrupted_start_of_a_missing_session_is_settled_and_its_host_left,
test:crates/farhelm/tests/e2e/host_reclaim.rs::an_interrupted_start_that_never_finishes_is_fenced_and_its_record_cleared

### R-6WJ4G: Records of tabs found gone

Any socket file its killed host left is removed with it.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart

### R-JWCYN: The socket scan

The scan finds what no record names. Each socket nothing serves is judged gone again before it is removed. It covers the
terminal hosts' socket directory only; the agent hosts' is the agent-host reclaim's (R-45HRB).

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::unrecorded_orphans_are_ended_and_a_stale_socket_removed_at_start

### R-0P9V7: How an orphan is ended

The verified signal goes to the process the adoption pinned, never to whatever serves the socket by then, and the socket
file is removed. Descendants that ignore the hangup are not looked for, as with `farhelm internal stop-terminal-hosts`
(accepted gap). An orphaned agent host is ended as R-45HRB says.

enforced_by:
test:crates/farhelm/tests/e2e/host_reclaim.rs::unrecorded_orphans_are_ended_and_a_stale_socket_removed_at_start, review

### R-ZBTJ4: When the reclaim runs

A supervisor that only constructs never reclaims. It runs once `serve` holds the right to serve and the second reload
has adopted every host the sessions account for and settled the reservations, and before it binds its socket, so no
create, tab operation or Delete runs beside it, and a client that sees the socket sees a state directory already
reclaimed, within what the budget allowed (R-S9BVK). The spawn fence is held as the reload's scan holds it. The
agent-host reclaim (R-45HRB) runs at the same point, concurrently, after the reload has started a runtime for every
`agent_host` row with a confirmed address, and for an unconfirmed launch whose own-generation host it verified through
its launch record (R-1PMHJ). A host the reload left unadopted is left by the reclaim when its tag names a known session,
of any generation, or cannot be read (R-45HRB).

enforced_by: review

### R-4445Z: The reclaim's ordinary cost

The ordinary start reclaims nothing. The two refusal windows are the scan's check, then the removal's own check.

enforced_by: review
