# After an older supervisor.db is restored, a newer run is shown as ended and its first Restart fails

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm's desktop app tells users with mismatched databases to restore both from a backup. Agents keep running through
that. If a session was restarted after the backup was made, Farhelm no longer recognizes its running agent: the session
is shown as ended, with nothing telling the user that the agent is still working. Clicking Restart stops the hidden
agent without asking and can then fail with an error, leaving the session with nothing running until Restart is clicked
again.

## Details

Bucket: `high`. A running agent is shown as ended, and Restart stops it and then fails, leaving nothing running until a
second Restart. It needs a database restore plus a Restart made since the backup. The unasked stop of a working agent is
recorded as its own item, in highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-hosts-1/f1`, `sup-core-2/l9`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-ZS4XF and R-S3JXN cover a rolled-back database for the start-up reclaim only. R-RZ3CE
covers stopping a program found in a recorded host, not the failed start. R-QGMNC's accepted gap is about sessions with
no row. R-9BG71's allowance for leftover runs is for Delete and Replace.

For a terminal agent whose restored row is at launch generation N while its live host is tagged N+1. All of this is from
source; nothing was executed. Paths are under `crates/farhelm-supervisor/src` unless given in full.

1. The desktop app's identity-mismatch message tells users to restore `supervisor.db` from a backup
   (`crates/farhelm-desktop/src/lib.rs`, around 1647-1665). The live host's record `<id>.<N+1>.host` still exists.
2. The session is listed as ended. `attribute_host_rows` looks for a host tagged with the row's own generation, then for
   an earlier one (`service/core/host_handover.rs:776-792`). A later one matches nothing, and the leftover list takes
   only earlier ones (`host_handover.rs:857-867`). The row names generation N's socket, which the earlier Restart
   removed when it ended the old host (`host_restart.rs:703-718`), so `by_named_socket` answers Absent and the reload
   commits `ObservedExit` (`service/core.rs:7604-7635`). The log says only that the terminal no longer exists. The
   start-up reclaim leaves the host alone because its session is known (`host_reclaim.rs:260-263`), and R-QGMNC's
   warning is only for sessions with no row.
3. Restart calls `settle_outstanding_launches` with no held host. The N+1 host answers, its program becomes a sweep
   root, and its record is left in place (`host_restart.rs:575-693`). The sweep then stops the agent.
4. `begin_relaunch_named` takes generation + 1 without looking at existing records (`store.rs`, "let generation =
   generation + 1", around 5243), so the new launch is also N+1.
5. The new launch spec `<id>.<N+1>.json` is written without trouble (`core.rs:16256`). The earlier run's shim must
   unlink its own spec before it can run an agent (`LaunchArtifacts::consume_spec` in `launch.rs`), so a live earlier
   run left none.
6. `spawn_agent_in_host` writes the host record with `write_private_file` (`host_launch.rs:616`), which publishes by
   hard link and refuses an existing file (`crates/farhelm-common/src/files.rs:474-487`, pinned by
   `write_private_file_is_0600_and_never_overwrites` at 1110). It returns `not_started` with `HostLeft::Nothing`.
7. `unwind_failed_host_relaunch` then calls `remove_host_record_best_effort` (`host_restart.rs:843`), which deletes the
   older live host's record although this launch never wrote it.

The generation stays advanced (`abort_relaunch` in `store.rs`: "deliberately NOT rolled back"), so the next Restart uses
N+2 and succeeds. If the backup is more than one Restart old, step 6 depends on whether a record for the row's next
generation still exists; the rest is the same.

After step 7 the leftover host, whose program is stopped and whose final screen is still held, has no record. A Delete
before the next supervisor start does not find it. The next start ends it, as superseded once N+2 is confirmed or as an
orphan once the session is gone.

The comment at `core.rs:16240-16255` states the assumption that breaks: "every launch writes a path no launch has used
before". The comment on `clear_launch_artifacts_fail_closed` says the same.

A directly integrated agent does not have the failed start: its Restart ends every settled host and removes its record
before it claims the generation (`direct_agents.rs`, `end_earlier_agent_hosts` before `begin_relaunch_named`; R-BQ832).

Why it is wrong: R-ZS4XF and R-S3JXN treat a restored older database as an event that must cost no running terminal, but
the reclaim they govern only keeps the host alive. Here the terminal is lost to the user all the same.

Verify: read the cited lines, or write a `host_relaunches`-style test that lowers the row's generation beside a live
host. No test found covers a host at a later generation than its row.
`an_earlier_agent_of_the_same_session_is_the_rows_own_at_its_address` (`host_handover.rs:1891`) covers only the helper,
for a host at the row's own socket.

Fix: at reload, when a session has a live host or launch record at a later generation than its row, do not record an
exit. Give the row an unavailable handle that names the cause, or move the row forward to that launch. For the failed
start, either end the settled hosts and remove their records before claiming the generation, as the direct agent Restart
does, or choose the new generation above every recorded one. Either way, during unwind remove a host record only when
this launch wrote it.

Confidence: confirmed by source reading.
