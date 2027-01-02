+++
summary = "Putting a terminal in a new host (and the rules an agent host shares with it): terminal kind committed first, the launch record drawn before the first stage, child environment (TERM, no TMUX), each tab its own host, Restart and in-place Replace settle earlier records and start fresh hosts."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/terminal-host"]
implements = ["terminal-core","terminal-tabs","session-creation","sessions-lifecycle","sessions-restart","process-cleanup","harness-codex","harness-grok","environments-credentials","direct-agents","durability-and-upgrades"]
implements_rules = ["R-MSEN9","R-9BG71","R-SBZ3E","R-K3WPG","R-W1MDY","R-48MNQ","R-1DHJ0","R-C34JG","R-1QVQG","R-ZKTPS","R-NEB0H","R-TNJT3","R-FEC0R","R-6BR2C","R-GF2WF","R-QQ90R"]

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_launch.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/relaunch.rs"
tag = "move"
reason = "Restart from recording the launch through the reply, to service/core/host_launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/replace.rs"
tag = "move"
reason = "in-place Replace shares Restart's stop, launch and recovery, to service/core/host_launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/replace_start.rs"
tag = "move"
reason = "starting the new agent during in-place Replace, to service/core/host_launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_restart.rs"
tag = "move"
reason = "Restart's new host and its cleanup obligations; to service/core/host_launch/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/host_tabs.rs"
tag = "move"
reason = "tabs in hosts; to service/core/host_launch/"

[[owns]]
path = "crates/farhelm/tests/e2e/host_restarts.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/e2e/host_relaunches.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/e2e/host_tabs.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 36 consumer rules across creates, the child environment, launch records, tab hosts and Restart's host handling; splitting tabs or Restart into child modules is a redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "36 rule summaries come to 6.3 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 33 crash-recovery and Restart-sequencing rules, each a separate ordering or fencing constraint; splitting needs a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "32 rule summaries come to 6.4 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Terminal hosts: launching into a host

What the rest of the supervisor (Delete, reload, the ticker, the protocol handlers) and through it the helm and the GUI
rely on when a session's agent or one of its tabs is put in a new terminal host: what is committed before anything
starts, the launch record every host start leaves, the child's environment, what a tab host is, and what Restart does
with hosts. The code is `crates/farhelm-supervisor/src/service/core/host_launch.rs`,
`crates/farhelm-supervisor/src/service/core/host_restart.rs`, `crates/farhelm-supervisor/src/service/core/relaunch.rs`
and `crates/farhelm-supervisor/src/service/core/host_tabs.rs`. For how an in-place Replace differs from Restart see
`crates/farhelm-supervisor/src/service/core/replace.rs` and R-FWBYQ. How Restart's steps are ordered, how a failed or
retried create is unwound, and how the next start converges after a crash are in this module's INTERNALS.

## Summary

**Creating in a host**

- R-M8Q1Y: A create commits the session's terminal kind together with the launching row, before anything starts.
- R-SCDAF: The host's child runs the ordinary launch command, so the agent keeps its per-launch scope; the host gets no
  scope of its own and lives in the supervisor's control group.
- R-YZJ61: A host's tag binds it to its session and launch generation; confirming the launch writes the host socket's
  name to the row's `terminal_address`.
- R-JBGB5: A retried create that finds the interrupted attempt's host or a later launch's record under R-FHJE0 replays
  the session as created and starts no host. When none of the signs in R-FHJE0 shows a launch and the launch records
  can't all be listed, it is refused and stays pending. A directly integrated agent's retry recovers only a verified
  current launch under R-1PMHJ and R-HQJ57. It adopts nothing while a later launch may still run. A terminal host is
  left to reload (R-HQJ57).

**The child's environment**

- R-C1KZ2: Beyond R-D454N, the host child's environment is the supervisor's, then the launch environment, then the four
  terminal variables over both for terminal and tab hosts; a directly integrated agent's agent host sets `TERM_PROGRAM`
  and `TERM_PROGRAM_VERSION` and leaves `TERM` and `COLORTERM` unset. On a Mac, `LANG=en_US.UTF-8` is added when none of
  `LC_ALL`, `LC_CTYPE` and `LANG` is set.
- R-XB5PP: The child also gets `SHELL` (the user's login shell, even under a test seam), `PWD`, and `PATH=/usr/bin:/bin`
  when nothing else gave one.
- R-0QARV: Beyond R-D454N, systemd's `LISTEN_*` variables never reach the child either, and no tmux server is asked
  anything for the launch.
- R-C9ZH7: The PATH the desktop app inherited, handed to a supervisor it starts as `FARHELM_SESSION_START_PATH`, is that
  supervisor's base PATH for new and restarted agent terminals and new shell tabs, which never see the variable itself;
  a reused supervisor keeps its existing environment (details in detail).

**Launch records**

- R-RDTSP: Before a host's first stage is given the launch spec, the launch's artifacts durably record (file and
  directory fsync) the host's drawn socket name and the first stage's process, pinned to its start identity.
- R-4PGFK: An agent's launch error does not remove its launch record, since the error settles the agent, not its host.
- R-WBJ5C: A tab host's start durably writes a launch record (boot-tagged when the boot ID is known, otherwise untagged,
  R-RDTSP) the same way, under `host_scan` until the tab is published, removed once its host is confirmed ended, at
  startup when its name carries another boot (R-CKFZJ), or by a confirmed force-delete that cannot read it (R-M9NRD). It
  is not a registry of tabs.
- R-SQ25T: A session kept as a launching record because its host could not be confirmed ended has that host ended by its
  Delete, found by the launch record.
- R-JNRMR: The supervisor-wide `host_scan` lock: host spawns hold it shared; removing an ended host's socket file and
  any scan of the socket directory inside a running supervisor hold it exclusively.
- R-A0APH: Delete's settling of its session's launch records does not take `host_scan`; the session's lifecycle claim
  keeps that session's own creates out.

**Tabs**

- R-MT8AT: Every terminal tab is a terminal host of its own, separate from the agent's host.
- R-HHQBD: Opening a tab requires the agent's host (terminal host or agent host) to still run (its program or its final
  screen or transcript); an ended host is the restart gap and an unreadable one refuses the open. A direct agent's
  runtime still connecting is waited for, up to one connection attempt's deadline, then refuses as unreadable.
- R-KM6WZ: A tab host's child is the tab chain (the forwarder, then `internal tab-shell`, in the tab's own scope on
  Linux); the tab's markers and credential reach only that child.
- R-S9BQ7: A tab host starts at the size of the agent's terminal, or 80x24 when that cannot be read.
- R-BWNEN: A tab host's tag names the session, the tab, its stable number (one above the highest the session's tabs hold
  or show, hidden ones included, or 1 with none), whether it runs in its own scope, and a creation time never at or
  below the session's newest tab's.
- R-YDVED: The tab strip and every tab lookup order a session's tabs by their tags' creation times; a tab whose shell
  exited or whose host ended is hidden at once.
- R-46B1R: Tab runtimes live in the session's cells, which Restart shares, so tabs keep running across Restart; Stop
  closes the tabs after stopping the agent.
- R-KX4TH: Opening a tab waits up to 250 ms for its shell to die; a shell dead by then refuses the open with the screen
  as its last words, and `host_scan` is let go as soon as death is seen.
- R-QM9QE: Any failure after a tab host started ends the host, sweeps the tab's scope and marker and removes its record,
  so a failed open leaves nothing (sweep root and exception in detail).
- R-W9XEF: A tab close acts only on hosts whose tag names that session's tab, or (for an unreadable startup placeholder)
  on the verified process serving the socket named in that tab's launch record (R-KW9AD); a close aimed at the agent's
  own runtime or an answering host tagged for another terminal is refused.
- R-KW9AD: A user or Stop close of an unreadable tab host ends it directly when its process is verified (adopted process
  or settled tab launch record); automatic dead-tab reap and unverified tabs still refuse unless an earlier close failed
  (detail).
- R-7KBNE: A tab close tells the attached viewer before ending the host, ends the host, runs a marker-only sweep, and
  removes the record only after a confirmed end and a successful sweep (order in detail).
- R-N72GW: A takeover displaces the previous client's attachments to every terminal of the session, tabs included; a
  grid attach to a tab uses the grid stream as an agent's does.

**Restart and hosts**

- R-FWBYQ: An in-place Replace (unused by the product) stops the agent as Restart does and starts another with its own
  agent ID. It carries over only undelivered messages between directly integrated agents. The session and its tabs stay.
  Recording a missing real path also joins any containing checkouts. Keep directory admission through launch or undo in
  that case (detail). Require the requested agent, launch and any failed run shown. Consent to stop work never covers
  the session's own agent when Farhelm can't judge its work or end. Separate consent covers a lost agent, including a
  failure shown as unknown that the host still can't identify, within unconditional Delete's limits for agents' hosts.
  Verified leftovers need neither consent (cases and limits in detail). For a marked terminal, rule out Restart before
  and after the stop.
- R-VYRDE: A Restart or in-place Replace of an agent in a host, or of a host row whose session holds no terminal, never
  reuses the host: it starts a new one.
- R-RZ3CE: After checking consent and before stopping anything, Restart or an in-place Replace settles agent records of
  both kinds newer than its held terminal (a chat settles all but its runtime's host). Without a held host settle all,
  even the current launch. For a terminal, an in-place Replace also checks records at and below the held launch, sweeps
  every settled terminal scope and keeps the records through the sweep (detail). Sweep settled chat scopes before ending
  those hosts and retiring their records (limits in detail). A start that cannot be settled, a checked record naming a
  terminal that a tab or another session holds, or another agent's host that answers at the row's generation or later,
  refuses either operation with nothing stopped. For a terminal agent check all held sockets before fencing any starter
  or contacting any recorded host, then check each again at contact. Restart skips records naming its own main terminal.
  Replace skips only that launch's own record and refuses any other naming it. Refuse a readable terminal tag that
  doesn't match the recorded session, agent role and launch. See detail for holder and recovery advice. An in-place
  Replace must confirm the end of another agent's host or one it can't read. Require consent to end an agent Farhelm
  can't judge except for verified leftovers (R-FWBYQ, limits in detail).
- R-BB0YW: Beyond R-2AHS7, Restart repeats the consent check right before the stop, after that settle (recovered chats
  without a live runtime check once before conversation verification, detail). Work found at the check without consent
  prevents Restart. For Codex (Farhelm), also recheck the target and goal before closing input and again after stopping
  a live run (R-KA324).
- R-817Q5: Beyond R-8Y3CF, an orderly supervisor stop during the seed encode refuses the Restart with the agent stopped;
  a seed missing for another reason starts the new terminal empty.
- R-KTME5: Beyond R-8Y3CF, only a running runtime gives a terminal's seed: a terminal session whose host ended while the
  supervisor ran, or with no old runtime, restarts with an empty terminal. A directly integrated agent's transcript can
  also come, after an unconfirmed launch no runtime caught up with, from that agent's newest recorded host still running
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). Its prompt record, undelivered list and the ID
  of any interrupted preferred load survive the loss of its host while the supervisor still holds them. An in-place
  Replace carries only the terminal size or, between directly integrated agents, only the undelivered list.
- R-J75PP: A viewer of the old host is detached before the relaunch ("session restarted"; a Restart refused before then
  keeps it attached) and reattaches to the new host's stream (grid, or a directly integrated agent's direct-agent
  stream); nothing streams from the old host afterwards.
- R-B1H60: Restart tries to end the old host before it replies, which keeps Delete out meanwhile; a host it cannot
  confirm ended keeps its record for Delete and the next start (accepted gap in detail).
- R-9A5TQ: A terminal Restart that finds its row deleted at confirmation sweeps the replacement's tree, ends both hosts
  and reports unconfirmed cleanup. For either kind of Restart, record pending cleanup only for a proven deletion with a
  recorded replacement Linux scope. A failed lookup proves no deletion. Given both conditions, record it if the
  process-tree sweep fails or, for a failed terminal start only, if the host or launcher could not be confirmed ended,
  even when a sweep from the pinned child succeeded. Keep any replacement launch record with the obligation (a reboot
  may clear the record first, R-CKFZJ). A directly integrated agent's Restart cleans up less for a deleted row (accepted
  gap in detail). For an in-place Replace apply each host's own rule.

**Accepted gaps**

- R-SBF9G: The earlier host of a restart whose replacement started, was never confirmed and is gone by the next start
  stays running until Delete, or until a later restart is confirmed and a supervisor starts.
- R-NKQG2: After a terminal agent's Restart that failed ambiguously in a running supervisor, the next Restart from it
  starts empty while the old host, with the history, runs on until superseded or deleted; a directly integrated agent's
  next Restart reads the old host first only for the same agent and only until a runtime catches up with the new one.
  Never read the previous agent's host after an ambiguous in-place Replace
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

## Rules

### R-M8Q1Y: The terminal kind is committed first

A create commits the session's terminal kind together with the launching row, before anything starts.

Why: a crash between the start and its confirmation then leaves a row that says where to look for the terminal.

A directly integrated agent's create commits `agent_host` (R-GYJQN) the same way, so the row says to look among the
agent hosts.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::a_row_written_without_a_terminal_kind_is_refused, review

### R-SCDAF: The agent keeps its launch scope

The launch is built up to its command as any launch is (the launch spec, the hooks, the login shell, and the shim's
command line with its `systemd-run --user --scope` wrapper), and the host's child runs that command. The agent therefore
keeps its per-launch scope, and the host gets no systemd scope of its own: it lives in the supervisor's control group. A
directly integrated agent's agent host is started the same way: its child runs the same launch command behind the
protocol pre-step (R-HRGEV).

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::the_agent_in_a_host_keeps_its_launch_scope,
test:crates/farhelm/tests/e2e/direct_agents.rs::the_protocol_survives_the_launch_scope_wrapper

### R-YZJ61: Tag and terminal address

Until the launch is confirmed, the launch record (R-RDTSP) names the socket.

enforced_by: test:crates/farhelm/tests/e2e/host_restarts.rs::an_unconfirmed_host_launch_is_found_by_its_tag, review

### R-JBGB5: A retry that finds the host starts no host

A launch record of a later launch counts whether or not it can be read. It shows that the session was started again
after the interrupted attempt, so repeating the create could run a second agent in it. The retry adopts nothing on that
record's word, and leaves the interrupted attempt's host alone while the later launch may still run (R-HQJ57).

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::an_interrupted_create_is_retried_without_a_second_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_replays_a_damaged_later_launch_after_settlement_failed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_waits_for_the_listing_then_replays_the_later_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retry_replays_a_published_chat_despite_an_incomplete_listing,
test:crates/farhelm/tests/e2e/host_restarts.rs::an_unconfirmed_host_launch_is_found_by_its_tag,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_adopts_an_unconfirmed_launch_once_its_socket_folder_passes

### R-C1KZ2: Layers of the child's environment

For terminal and tab hosts (R-D454N), `host_child_env` layers the launch environment over the supervisor's and sets
`TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=farhelm` and `TERM_PROGRAM_VERSION` (the launch build's
version) over both. A directly integrated agent uses pipes. Its `agent_host_child_env` keeps the program and version but
clears `TERM` and `COLORTERM` from both layers so programs have no reason to emit terminal colors. The launch shim
clears them again for `protocol_stdio` children after login.

The Mac's language default counts an empty variable as not set. It is in place before the user's startup files run, so
what they set wins.

Why: a supervisor started from some other terminal then passes none of that terminal's claims on. On a Mac neither a
launchd job nor an app opened from the Dock is given a language, and programs without one garble text that is not ASCII.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::pipes_keep_program_identity_without_terminal_capabilities,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::direct_restart_starts_without_terminal_capabilities,
test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_child_gets_the_supervisors_environment_in_farhelms_terminal,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_environment_applies_under_the_terminals_variables,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::a_mac_child_without_a_language_gets_a_utf8_one,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::a_linux_child_gets_no_language_from_farhelm,
test:crates/farhelm/tests/e2e/host_creates.rs::the_login_shell_starts_in_farhelms_terminal_with_no_tmux

### R-XB5PP: SHELL, PWD and a default PATH

After the four terminal variables, the child's environment sets `SHELL` to the user's login shell (also when a test seam
replaces the launch shell), `PWD`, and `PATH` as `/usr/bin:/bin` when neither the supervisor nor the launch environment
gave one.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_environment_applies_under_the_terminals_variables,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::without_a_path_the_child_gets_a_default

### R-0QARV: Nothing claims tmux

Beyond R-D454N (no `TMUX` or `TMUX_PANE`): `TMUX`, `TMUX_PANE` and systemd's `LISTEN_*` variables are never passed on to
the host's child, whatever the supervisor's or the launch environment holds. A supervisor started inside the user's own
tmux has the first two in its environment, and the child is in no tmux. Nothing in the child's environment claims tmux,
and no tmux server is asked anything for the launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_child_gets_the_supervisors_environment_in_farhelms_terminal,
test:crates/farhelm/tests/e2e/host_processes.rs::a_supervisor_runs_no_tmux_even_when_handed_one

### R-C9ZH7: The app's starting PATH

The desktop app passes the PATH it inherited at launch separately to the supervisor it starts, as
`FARHELM_SESSION_START_PATH`, using the normal session default if PATH was absent at app launch.
`farhelm supervisor run` reads it once. New and restarted agent terminals and new shell tabs use it as their base PATH
and strip the handoff variable, even when the launch environment sets it again. A reused supervisor keeps its existing
environment.

Why: a session's login shell then applies its own startup files once; running them over the already resolved login PATH
can reorder entries, as macOS's `path_helper` does.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::a_desktop_supervisor_restores_the_sessions_starting_path

### R-RDTSP: The launch record comes before the spec

The host's socket name is drawn before the host's first stage starts. The first stage starts nothing until it has read
the launch spec whole. Before it is given the spec, the supervisor records the socket's name and the first stage's
process, pinned to its start identity, in `<state>/launch/<id>.<generation>.boot-<tag>.host`. The tag is the first 32
lowercase hexadecimal digits of the SHA-256 of the host's boot ID. The name omits the boot part when the host reports
none or it cannot be read. The write never replaces an existing record, with or without the boot part. It fsyncs the
file before linking it and the directory afterwards. A failure even at that last step keeps the spec from the first
stage.

Readers look for this boot's name first, then the untagged name only if the first is missing. Without a boot ID they
look for either form in the launch directory. Multiple matches then leave the lookup unresolved, as does any error other
than a missing file. The record's first line names its format. R-M9NRD says what Delete does with one it cannot read. A
directly integrated agent's start writes the same record under its own first line, `farhelm launch agent-host 1`, which
is the only thing that says its socket is in the agent hosts' directory.

An accepted gap is that a build from before boot tags does not see a tagged record. If it is put back on the same
database schema, its startup can end a live tab's host and its Delete can miss a host. Downgrades are not promised
(R-14F9Q).

enforced_by: test:crates/farhelm-common/src/files.rs::durable_publication_syncs_file_before_link_and_dir_after,
test:crates/farhelm-common/src/files.rs::durable_publication_stops_at_each_failure,
test:crates/farhelm-common/src/files.rs::durable_publication_refuses_an_existing_name,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_file_names_round_trip_through_the_parser,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::host_publication_preserves_untagged_records_on_collision,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::host_record_lookup_requires_unambiguous_evidence,
test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_record_round_trips_and_refuses_anything_else,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_launch_record_round_trips_and_refuses_other_formats,
test:crates/farhelm/tests/e2e/host_creates.rs::a_retry_waits_for_an_interrupted_first_stage_and_finds_its_host, review

### R-4PGFK: The record outlives a launch error

The host may still run, showing the failed launch's final screen, and is named nowhere else while the row's
`terminal_address` is empty.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::a_launch_error_keeps_the_host_record_of_a_live_host

### R-WBJ5C: A tab host's launch record

Like an agent's start, a tab host's start durably writes a launch record before its first stage is given the spec, under
the same `host_scan` fence (R-JNRMR) until the tab is published. The record
(`<state>/launch/<id>.tab-<tab id>.boot-<tag>.host`) has the same format, boot tag and fallback to an untagged name as
an agent's (R-RDTSP). The record is removed once its host is confirmed ended, at startup when its name carries another
boot (R-CKFZJ), or by a confirmed force-delete that cannot read it (R-M9NRD). It is how Delete finds a tab host no
runtime holds, and how a restarted supervisor knows which socket to ask, cross-checked against the host's tag.

enforced_by: test:crates/farhelm-common/src/files.rs::durable_publication_syncs_file_before_link_and_dir_after,
test:crates/farhelm-common/src/files.rs::durable_publication_stops_at_each_failure,
test:crates/farhelm-common/src/files.rs::durable_publication_refuses_an_existing_name,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_file_names_round_trip_through_the_parser,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::host_publication_preserves_untagged_records_on_collision,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::host_record_lookup_requires_unambiguous_evidence,
test:crates/farhelm/tests/e2e/host_tabs.rs::an_interrupted_tab_start_is_settled_and_adopted_at_restart,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_frozen_tab_at_restart_is_listed_and_deleted_only_when_covered, review

### R-SQ25T: Delete ends a host a create could not

enforced_by:
test:crates/farhelm/tests/e2e/host_creates.rs::an_unusable_host_that_cannot_be_ended_keeps_the_launching_record,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_finds_the_host_of_a_session_without_a_terminal, review

### R-JNRMR: The host_scan lock

The supervisor-wide `host_scan` lock keeps host spawns apart from what must not overlap them. A host spawn holds it
shared from just before the first stage starts until the host's entry is published, or until the create gives the host
up. It is held exclusively by the removal of an ended host's socket file (by any path that ends a host, such as a
create, Restart, closing a tab or a failed tab open, ending a direct agent, Delete, reload's ending of a superseded host
(R-SC37A), and the startup reclaim), and by any scan of the socket directory inside a running supervisor (today
`serve`'s reload, the startup reclaim, R-ZBTJ4, and launch-directory recovery, R-WQRM7).

Why: the re-verifying socket removal requires that nothing binds sockets in the directory meanwhile, and a scan would
take a host over from the create that is starting it.

enforced_by: review

### R-A0APH: Delete's record settling and host_scan

enforced_by: review

### R-MT8AT: One host per tab

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::a_host_tab_beside_a_host_agent_opens_attaches_and_closes,
test:crates/farhelm/tests/e2e/host_processes.rs::a_bare_supervisor_run_creates_agents_and_tabs_in_hosts

### R-HHQBD: The tab-open gate

The gate asks the agent's host: it must still run, either with its program or showing its final screen. A host that has
ended is the restart gap. Refuse the open as a conflict even when Restart is unavailable (R-3XDE5, R-1B2H0). A host that
cannot be read refuses the open. A directly integrated agent's session asks its agent host the same question through the
agent's runtime: a host that still serves the agent or its final transcript takes tabs. A runtime still connecting to
its host has not answered yet, so the open waits for its answer, up to one connection attempt's deadline, and a runtime
still connecting then refuses the open as a host that cannot be read.

enforced_by:
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::opening_a_tab_on_a_restart_gap_session_is_a_restart_first_conflict,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::opening_a_tab_on_a_runtime_that_never_connects_refuses_as_unreadable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::opening_a_tab_waits_for_a_connecting_runtime_and_takes_its_answer,
review

### R-KM6WZ: A tab host's child

The tab chain is the forwarder, then `internal tab-shell`, in the tab's own systemd scope on Linux. Its environment is
the one an agent's command gets, plus the tab's markers and credential, which reach only the child, never the host
process.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_starts_its_helper_through_the_forwarder_in_the_layout,
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_environment_carries_the_complete_spawn_contract, review

### R-S9BQ7: A tab's starting size

The size is that of the agent's terminal as its host's emulator has it.

enforced_by: review

### R-BWNEN: A tab host's tag

Why: a clock stepped backwards then cannot reorder the session's tabs.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_new_tab_is_stamped_after_the_sessions_newest,
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::a_new_tab_numbers_past_hidden_and_displayed_tabs

### R-YDVED: Tab order and hiding

enforced_by:
test:crates/farhelm-supervisor/src/service/core/host_tabs.rs::host_tabs_list_in_creation_order_and_the_reap_picks_finished_ones,
test:crates/farhelm/tests/e2e/host_tabs.rs::an_exited_host_tab_is_reaped_on_its_hosts_exit,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_whose_host_is_killed_is_reaped

### R-46B1R: Tabs across Restart and Stop

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_of_a_host_agent_keeps_its_host_tabs,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::stopping_the_agent_closes_a_host_tab_and_its_daemonized_child

### R-KX4TH: A shell that dies at open

Whether the shell died is judged from the runtime's view of the child. A shell dead by then refuses the open, with the
emulator's screen as its last words, once the host's exit record has been processed (waiting two seconds at most for
it). The `host_scan` fence is let go as soon as the shell is seen not alive, so that wait holds up no other host's spawn
or socket removal.

enforced_by:
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_shell_dead_at_open_is_refused_with_its_last_words_and_leaves_nothing

### R-QM9QE: A failed open leaves nothing

The host is ended through its `Shutdown`, else the verified signal. The sweep is rooted at the child only when a runtime
pinned it: a failure before the runtime adopted the host sweeps with no root, never with one read from an unverified
pid. Whatever could not be confirmed cleaned up is named in the refusal.

Exception: a host that cannot be confirmed ended keeps its record, by which its session's Delete finds it.

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::an_open_that_fails_after_its_shell_started_leaves_nothing,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_open_failed_before_adoption_sweeps_its_shells_jobs, review

### R-W9XEF: What a tab close may act on

An adopted tab's tag was written at open or checked at reload. Its close ends only that host (R-FYA95). For a startup
placeholder the close must settle this tab's record (R-WBJ5C, R-KW9AD). A readable tag must name both this session and
this tab (R-MSEN9). A tag naming the agent, a sibling tab or another session refuses the close.

When the recorded host does not answer usefully or its tag cannot be read, a socket name alone is insufficient
(R-BXHPM). Before sweeping, check that the candidate's command line ends in `--socket` and the exact recorded socket
path, as Delete does (R-JTD92). Only the verified signal may end it, checking its start identity and the full path again
for each signal (R-BY6RJ).

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::close_spares_a_different_terminal_at_the_recorded_socket,
test:crates/farhelm-supervisor/src/hosts/terminal/tests.rs::a_tab_reconnect_checks_the_tag_before_read_or_shutdown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_an_unreadable_tab_on_retry_spares_a_replacement,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_refuses_agent_and_sibling_tags,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_an_unreadable_tab_sweeps_the_pinned_child_and_spares_a_replacement,
test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling, review

### R-KW9AD: An unreadable tab host

A user's Close and Stop's tab close can end an unreadable tab through its adopted process. Without that identity the
close refuses unless the tab is a startup placeholder. For a placeholder, the supervisor must own the state directory
and read the tab's launch record afresh under the lifecycle claim. Before fencing the recorded start or contacting the
socket, check the socket directory (R-9K9QQ) and rule out a socket held by the agent's terminal or another tab's runtime
(R-K6QFQ). The socket must match the placeholder's unless the record was unreadable at startup, in which case the
placeholder has only the record's path.

A missing or damaged record (R-M9NRD), a refused directory, a socket mismatch or collision, a start that cannot be
settled, a foreign tag or an unknown process refuses the close (R-W9XEF). Even with a verified host the close refuses if
its running child cannot be pinned (R-KQHJK) or a required scope check fails (R-V4D35, R-EJ80N). R-7KBNE covers a host
already gone.

The automatic reap skips an unreadable tab unless an earlier close marked it for retry (R-7FHN1). A retry, automatic or
by hand, must verify a placeholder again unless the host's end is confirmed (R-P4JPM).

enforced_by: test:crates/farhelm/tests/e2e/host_tabs.rs::closing_a_frozen_tab_spares_the_agent_and_its_sibling,
test:crates/farhelm/tests/e2e/host_tabs.rs::stop_ends_a_frozen_tab,
test:crates/farhelm/tests/e2e/host_tabs.rs::close_and_confirmed_delete_end_a_tab_with_an_unreadable_tag,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_an_unreadable_tab_requires_an_adopted_process,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_checks_the_directory_before_contact,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_checks_a_repaired_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_requires_a_pinned_child

### R-7KBNE: The order of a tab close

Under the session's lifecycle claim, the reap checks a failed close's retry deadline, or otherwise checks for a
processed exit or a host known gone. A close then uses the scope the tag names; roots the sweep at the child only while
it runs; tells the attached viewer the tab closed before the host ends (a grid stream would otherwise report its
terminal ended first); ends the host as a failed open does (R-QM9QE), except that for a runtime that judged its host
gone from its socket alone, the process it adopted is confirmed gone first, by the verified signal; runs a marker-only
sweep to catch what outlived the hangup; and removes the record only once the end is confirmed and that sweep succeeded.
R-P4JPM says what happens when it fails.

A user's Close or Stop's tab close follows the same order for an unreadable adopted host. It roots the sweep at the
child pinned at adoption (R-KQHJK) and ends only the adopted process by the verified signal. A replacement at the socket
is left alone (R-NJAEC, R-FYA95).

For a startup placeholder, settle the record first (R-KW9AD). If the host answers with the tab's tag, keep its scope
choice for retries, pin its running child and shut the host down after the sweep over that same checked connection.
Otherwise, a host that may still run can be ended only by the verified signal (R-W9XEF). If the tag was never read, the
scope is unknown. Both sweeps then require the portable sweep and, on a platform with scopes, a usable scope manager
(R-TMNM3, R-V4D35, R-EJ80N).

On a user's or Stop's first close while the host may still run, a failed pin, required scope check or sweep before the
end leaves the tab attached, unmarked and with no attempt to end the host (R-W9PAV). Finding a placeholder's host
already gone confirms its end. Its one sweep counts as the sweep after the end, with the same scope requirements.
Failure there or in the scope check is reported, hides the tab, hints a listing change and marks it for retry (R-YDVED,
R-MQYER). Once the end is confirmed, retries of a placeholder only sweep.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_gone_placeholder_hides_it_and_retries_only_the_sweep,
test:crates/farhelm-supervisor/src/service/core/tests/user_manager.rs::closing_a_placeholder_remembers_its_scope_on_retry,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_placeholder_retries_only_an_unconfirmed_end,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::closing_a_tab_whose_runtime_reads_gone_confirms_its_process_first,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_closed_tabs_channel_receives_its_detached_notice,
test:crates/farhelm/tests/e2e/host_tabs.rs::a_tab_close_whose_last_sweep_fails_keeps_the_tab_for_the_reap, review

### R-N72GW: Takeover and grid attach for tabs

enforced_by:
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_second_lease_takes_over_both_terminals_of_one_session_only,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_takeover_displaces_a_host_agents_grid_attachment,
review

### R-FWBYQ: An in-place Replace

An in-place Replace stops a session's agent and starts another in its place. The session keeps its ID, folder, tabs,
attachments, credential and notifications. Follow Restart's rules for the folder, checkout and environment, the order of
the steps and which failure restores the previous launch (R-6T2HM). Check for work as Restart does. Require separate
consent to end an agent Farhelm can't judge when the session shows its agent as unknown.

Settle every other launch found running. A run of an earlier launch, or a later one of the session's current agent,
needs no consent of its own once its process is verified (R-9BG71). The same goes for the session's own run if its
runtime was lost while the session showed its agent as ended. Another agent's host that answers at the row's number or
later, and a host that doesn't answer usefully but whose process is known, need the consent to end an agent Farhelm
can't judge (R-RZ3CE, R-JTD92). Refuse over any other.

The old conversation needn't be readable or resumable. The new agent can be of another kind and type. Require the launch
and agent in the request, and the failed run if one was shown (R-9BG71). Accept an unidentified failure only if the
request says the run was shown as unknown and carries that separate consent. The host must still report a failure it
can't identify. If it now identifies the run or the failure has cleared, refuse.

For a session without a recorded real path, keep directory admission until the launch or its undo is settled. Record the
folder's real path and join every managed checkout containing it (R-QQ90R) in the launch transaction. Undo removes the
path and only the memberships added then.

Refuse where two terminals claim one launch or an agent's record names a socket held by a tab or another session.
Neither contact nor end a tab. A tab's own problems don't block replacement.

An in-place Replace can require an ended agent. Keep the refusals of a bulk Replace and of an agent's Replace (R-M429Y,
R-0RPAD) except those about tabs and Delete's guard. Check consent and the failed run instead. An agent can't replace
over another agent's launch at the row's number or later (R-PJ6RK). For a marked terminal, rule out a resumable
conversation before stopping anything and again under the capture lock after the stop. A first report can arrive in
between. If Restart is now possible or can't be ruled out, start nothing and report the stop and the offer of Restart.

The new agent gets its own ID and nothing of the previous agent except undelivered messages when both are directly
integrated (R-BQ832). The transaction that records the launch also stores a notification naming the previous
conversation if its ID is known. Restoring the previous launch withdraws it and every other notification of the failed
launch before any client sees them (R-2Q321).

With consent to end an agent Farhelm can't judge, an in-place Replace can replace an agent Farhelm lost track of. For
agents' hosts only, end what an unconditional Delete would end and refuse where it would refuse (R-FYA95, R-JTD92). End
what the settled launches left in their scopes too. The app and CLI still use the two-session Replace (R-FHFW5).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replace_keeps_the_session_and_its_running_tab,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replace_refuses_a_second_terminal_at_the_held_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replacement_matches_create_in_every_session_column,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_waits_for_a_late_report_before_naming_the_old_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_joins_the_checkout_behind_an_old_alias,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_ends_verified_leftovers_without_consent,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::bulk_replace_spares_a_late_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_requires_consent_for_an_unidentified_failure,
test:crates/farhelm-supervisor/src/service/core/tests/replace.rs::replacing_twice_then_restarting_resumes_only_the_last_agent,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::bulk_rechecks_the_first_conversation_during_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::bulk_refuses_an_unsaved_or_unverifiable_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::only_the_app_can_replace_an_unconfirmed_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::agent_replace_checks_only_agent_starters,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::agent_replace_refuses_a_silent_competing_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::replace_checks_the_tag_the_chat_runtime_already_refused_before_sweeping,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::bulk_replace_checks_the_detached_chats_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_spare_host_does_not_cost_the_chat_its_history,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_refuses_a_duplicate_after_an_unconfirmed_start,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_compares_the_placeholder_and_recorded_terminal_tags,
test:crates/farhelm-supervisor/src/service/core/tests/replace_sources.rs::crossing_agent_requests_refuse_while_both_commands_are_held,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_checks_whose_agent_it_finds_during_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::a_record_naming_a_held_terminal_refuses_before_contact,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_refuses_a_held_chat_before_contact,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_sweeps_a_missing_hosts_scope_and_leaves_tab_scopes_alone,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_checks_the_checkout_before_stopping,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_checks_the_failed_run_at_every_consent_level,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_refuses_an_old_request_after_restart_undo,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_clear_names_the_last_conversation_but_undo_restores_the_saved_one,
test:crates/farhelm-supervisor/src/service/core/tests/replace_prompts.rs::a_failed_named_open_keeps_the_replacement_and_the_old_conversation_notice,
test:crates/farhelm-supervisor/src/service/notifications.rs::replacement_names_the_old_agents_conversation_without_promising_resume,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replacement_keeps_only_undelivered_prompts, review

### R-VYRDE: Restart never reuses a host

Why: a host runs one child for its whole life. The same holds for an agent host: a directly integrated agent's Restart
or in-place Replace starts a new agent host (R-BQ832).

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_of_a_host_agent_stops_its_tree_before_a_new_host_starts,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_terminal_less_host_row_restarts_in_a_new_host

### R-RZ3CE: Restart settles newer starts first

An in-place Replace follows the old agent's Restart with these differences. For a terminal, check even records at or
before the held launch and refuse a damaged one (R-FWBYQ). The check for held sockets below covers them too. Check a
competing record at the held launch too. Sweep the scopes of settled terminal launches as well as chat launches. Keep
every settled launch's record until its sweep is confirmed, even when its host is gone.

For another agent's host at the row's launch or later, or any host it can't read, require consent to end an agent
Farhelm can't judge, within R-FWBYQ's limits. Verified earlier runs need no consent of their own. Sweep their agents and
end those hosts before opening the launch. Refuse if an end can't be confirmed. Keep the current agent's host whose
history was read until publication (R-5S878).

Under the session's lifecycle claim, once the consent a working agent needs has been checked (so a refusal touches
nothing) and before anything is stopped, a terminal Restart settles the session's agent launch records after the
generation of the host its terminal holds (judged by the host's tag; every record when the terminal holds no host), as a
retried create settles its own: the recorded first stage is waited for and then ended with the verified signal; a gone
host's earlier terminal record is removed. Include the pinned child of a running program the record identifies in the
agent's stop, except on refusal. A start that cannot be settled refuses Restart with nothing stopped. So does another
agent's host answering for the row's generation or a later one (R-6EKEX), even if its program has exited. Check this
during settlement, since a host found at startup may have gone. Which records Restart leaves alone is R-R68CG and
R-9QPBX.

Before ending any recorded starter or contacting any recorded host, a terminal's Restart or in-place Replace refuses if
a terminal record it checks names a socket that a tab or another session holds. Check again just before contacting each
host, since recovery can adopt one meanwhile (R-WQRM7). Restart checks the records it settles, Replace also those
through the held launch. Restart passes over a record naming the session's own main terminal. Replace passes over only
the held launch's own record and refuses any other that names it. The refusal names the record and, when known, the
terminal's holder, and says how to free the terminal. Retrying alone helps only while a hidden tab awaits cleanup
(R-YDVED) or another session restarts. If another session holds it, don't suggest deleting this one, since Delete
refuses such a record too (R-EEMBV).

A host nothing holds that either operation contacts must be tagged for this session, agent role and recorded generation.
Otherwise refuse and leave its program running because the recorded start is still unaccounted for. Name Delete as a way
out only if the tag names this session.

The record decides which kind of host to check. For either Restart, a launch of the other kind belongs to another agent.
Check that kind's socket directory before fencing any start (R-9K9QQ). Never take over a held connection (R-K6QFQ). For
each launch of the other kind require a gone launch or a host tagged for this session, agent role and recorded
generation. Finish settling before ending any host, even one whose program has exited.

A terminal Restart sweeps the scope of every chat launch it settles, even one whose host is gone. Keep the records until
the sweep is confirmed so another attempt can find those scopes. Then end each such host over the connection kept for
the sweep (R-KQHJK) and remove the records. Startup never ends chat hosts (R-SC37A). If an end cannot be confirmed, log
it and keep that record for Delete. The sweep already stopped the agent, so Restart can proceed.

When a launch record cannot be read or decoded, the refusal names it and gives the recovery advice in R-M9NRD. Retrying
alone cannot repair the record.

A directly integrated agent's Restart leaves alone only the host its runtime holds, found by that host's socket rather
than by a generation, and settles every other agent launch record of either kind, earlier ones included
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). With no runtime it holds no host, so the current
launch's own record is settled like the rest: a launch never confirmed that the reload or a retried create could not
adopt (R-1PMHJ), whose first stage may still be starting an agent or whose host may run one. Nothing else reads that
host, so Restart reads the transcript it would carry from the current agent's newest settled host before ending it
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

Why: a host start that outlived the request or supervisor that made it still holds the whole spec in its first stage and
could start a second agent after the new launch, with no marker or scope a sweep would find. A host nothing holds is no
different when it is the current launch's: left running, its agent would resume the conversation beside the new one, and
nothing would end it until Delete.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_checks_all_held_terminals_before_contact,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_waits_for_a_hidden_tabs_cleanup,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_names_a_duplicate_tab_as_shown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_refuses_an_unheld_terminal_with_the_wrong_tag,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_skips_an_older_record_naming_a_tab,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::replace_checks_held_terminals_before_settling_a_valid_leftover,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::replace_names_a_tab_recorded_at_the_held_launch,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::replace_checks_a_lost_terminals_launch_before_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_rechecks_a_tab_published_during_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
test:crates/farhelm-supervisor/src/service/core/tests/replace_mixed.rs::replace_ends_both_hosts_claiming_one_launch,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::an_unreadable_chat_must_end_before_replacement,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_sweeps_a_missing_hosts_scope_and_leaves_tab_scopes_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_refuses_another_agent_found_during_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_sweeps_a_gone_chats_scope_before_retiring_its_record,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_keeps_a_swept_chats_record_until_its_host_ends,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_ends_only_chats_newer_than_its_held_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::terminal_restart_refuses_a_chat_record_naming_another_launch,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::chat_restart_checks_all_terminal_hosts_before_retiring_any,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_carries_the_newest_old_hosts_last_words_and_waiting_prompts,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_fences_an_earlier_restarts_held_start_first,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_without_consent_touches_no_program_of_a_working_host_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_with_no_runtime_settles_the_rows_own_launch_first,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_with_no_runtime_refused_by_its_own_launchs_record_says_so,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_an_earlier_launch_record_this_build_cannot_read,
review

### R-BB0YW: Consent is checked again after the settle

For Codex (Farhelm), after settling earlier starts and before closing input, also check the target and goal (R-KA324).
If the old run was running, repeat that check after stopping it, before starting its replacement. The goal could change
right up to exit. On a second refusal reopen the previous runtime for viewing and report that the old run ended without
a replacement.

Beyond R-2AHS7 (the supervisor applies the working rule from its own reading at the moment of the restart): since the
settle (R-RZ3CE) can wait seconds and the agent's input is not held meanwhile, the consent check is repeated right
before the stop. An agent that started working while the settle ran refuses the Restart, leaving only what the settle
did to strays.

A directly integrated agent's Restart repeats the check as its old runtime stops taking input, in one hold of the lock
the runtime's input takes, so no prompt can set the agent working between the check and the close, and a refusal leaves
the runtime and its viewers as they were (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). At each
check take the status and confirmed background work from one reading. The last check uses the core under that lock,
since the published status can lag. A child starting while the parent waits can require consent even though the session
still reads Waiting.

Without a live runtime, Restart checks the newest settled host it reads once before verifying the conversation
(including any Codex probe under R-KA324). A refusal reconnects the agent (R-BQ832).

Accepted gap: Restart stops the host without checking it again after verification. With no live runtime attached to
accept client input during verification, Farhelm accepts this risk and skips a second journal read before sweeping.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recovered_working_chat_requires_consent_before_restart,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_asks_again_for_consent_after_settling_earlier_starts,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_rechecks_background_work_at_close,
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_rechecks_the_inspected_goal_after_settlement,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_a_prompt_sent_while_it_settles_and_keeps_the_viewer,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working

### R-817Q5: A stop during the seed encode

Beyond R-8Y3CF (an unreadable scrollback starts the new terminal empty): the old runtime is still on the session map
while the seed is encoded, so an orderly supervisor stop cancels the encode and the Restart is refused, with the agent
stopped. A seed missing for another reason, such as an encoder that failed, starts the new terminal empty.

A directly integrated agent's Restart encodes no seed: it copies the transcript from its runtime's state before it stops
the agent, so a supervisor stop cannot interrupt a read in progress. When it reads one from a settled host instead
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832), that also comes before anything stops, so an
interrupted read leaves every host and record as it was.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_old_host_that_hangs_up_refuses_the_restart_for_now,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_during_a_restarts_seed_refuses_it_promptly,
review

### R-KTME5: Only a running runtime gives a terminal seed

An in-place Replace carries the terminal size without a seed. Between directly integrated agents it carries only the
undelivered list with its warnings (R-BQ832).

Beyond R-8Y3CF (a terminal that is gone starts the new one empty): a session whose host ended while the supervisor ran
(its runtime has ended) restarts with an empty terminal, as after a supervisor restart, where a host that is gone has no
runtime to read at all. A session with no old runtime to read restarts with an empty terminal.

Why: R-8Y3CF promises the scrollback only while the terminal still exists, and keeping it for a host that died would
need a second encode path for a rare case.

A directly integrated agent's Restart carries a transcript from a runtime that has adopted its host, or, when its launch
was never confirmed (or its session stands for a later launch the start could not read,
`crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, R-6EKEX) and no runtime of the running
supervisor ever caught up with that launch's host, from that agent's newest recorded host still running, which it reads
before ending it (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). With neither, the new agent host
starts with no carried transcript and no separator. It still carries the prompt record and undelivered list a runtime
here kept when the host went, with a warning for each undelivered or possibly undelivered prompt, including those
settled before the host went (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR). It also carries the ID
of the conversation whose preferred load was interrupted, so the next Restart can try resume first (R-A6JEC). Keep that
information across failed Restarts even if there is no runtime left or the replacement never answers. Once the host is
gone, a supervisor restart or reboot loses it. Prompts held only by a host that is gone and that this supervisor never
adopted (after a reboot, say) go with that host, unnamed.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_after_the_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_carries_only_its_own_agents_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_when_the_replacement_stops_answering,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::only_an_unconfirmed_launch_nothing_followed_reads_an_older_host,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_reader_woken_by_a_gone_host_never_finds_its_run,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_lost_host_leaves_the_interrupted_load_for_restart,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_read_keeps_an_interrupted_load_even_after_exit,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did,
review

### R-J75PP: The viewer across Restart

A viewer of a directly integrated agent is detached when Restart closes the old runtime, before the agent is stopped,
and attaches again to the new runtime's direct-agent stream. A Restart refused before that close leaves the viewer
attached.

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_viewer_is_detached_and_reattaches_to_the_new_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_reopens_the_old_host_when_its_scope_wont_empty,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_refuses_a_prompt_sent_while_it_settles_and_keeps_the_viewer

### R-B1H60: Ending the old host before the reply

How the old host is ended, and what happens when its end cannot be confirmed, is R-5S878.

Accepted gap: a wedged old host can hold the Restart's reply for the runtime's 15-second `Shutdown` bound plus the
verified signal's graces.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart,
review

### R-9A5TQ: A Restart that loses its row

After an in-place Replace treat each host as its own kind's Restart does. A directly integrated old agent's host may
stay running. Its agent was already stopped. Drop the old session entry unless a newer one has taken its place.

Record the session ID and replacement generation in `supervisor.db` for the startup retry (R-TTSY5). Keep any
replacement launch record with the obligation. The record can go once the host is confirmed ended and the tree was
swept, or when startup clears one whose name carries another boot (R-CKFZJ), before the retry, which then only sweeps.

During a failed terminal start, a launcher that could still start a host makes an empty scope inconclusive. The sweep
still runs when the new host's child was pinned, and the obligation stays. At terminal confirmation the sweep comes
first, so a host that fails to end after a successful sweep adds no obligation.

Accepted gap: a directly integrated agent's Restart cleans up less for a deleted row. A failed start whose sweep
succeeds adds no obligation, even if the new agent host could not be confirmed ended or the launcher could still start
one, so the Restart leaves behind an agent left or started there, and a later supervisor start does not end a host that
still runs. A failed start that keeps the replacement (R-C0AHZ) also lists the deleted session again. At confirmation
the Restart ends only the new agent host and leaves the old one running. It does no sweep, reports no failure to end the
new host and adds no obligation.

Why accepted: a Restart holds the session's lifecycle claim until it finishes, and Delete waits for that claim. A create
that fails or is refused can delete its row without the claim, but never one a Restart has opened a generation on: a
create in progress is not a session Restart can find, and a refused retry deletes only a row whose launch generation is
still zero. A Restart opens a new generation before it starts anything. So no known path deletes the row once the
replacement can start.

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_that_loses_to_delete_ends_both_hosts,
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::replacement_does_not_publish_a_deleted_session,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_restart_that_loses_its_row_at_confirmation_ends_the_new_host,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_reboot_leaves_only_the_scope_to_retry_after_a_failed_restart,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_failed_replacement_keeps_scope_cleanup_when_its_row_is_deleted,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_deleted_sessions_failed_replacement_ends_its_agent_and_keeps_its_scope_cleanup,
review

### R-SBF9G: An unconfirmed replacement that died

Its launch record names nothing, so the crash fallback (R-HQJ57) does not apply.

enforced_by: review

### R-NKQG2: An ambiguous failure in a running supervisor

After an ambiguous in-place Replace the old host belongs to another agent. Never read it.

An ambiguous failure is one where the replacement host's end, scope or process-tree cleanup could not be confirmed
(R-ZWW0Y). The session then holds no terminal. A directly integrated agent's session holds no runtime then, or one on
the new host when that host may remain. Once that runtime has caught up with the new host, the next Restart carries its
transcript, or none if that host has since gone, and does not read the old host
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

enforced_by: test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_fences_an_earlier_restarts_held_start_first,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::only_an_unconfirmed_launch_nothing_followed_reads_an_older_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_conversation_survives_restarts_that_fail,
review
