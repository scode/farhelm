+++
summary = "Terminal host processes and each host's runtime: private socket dirs (hosts, and agents for agent hosts), socket names, starting a host, the client tag, connecting (always takes over), discovery, verified signalling, stop-terminal-hosts (which ends agent hosts too); snapshot restore before adoption, replay by delivered_end, checkpoints, input epochs, the unacked-input bound, reconnect limit, kill-root pinning."
depends = ["crates/agent-host","crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/grid","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/procs","crates/farhelm-terminal-emulator","crates/terminal-host"]
implements = ["terminal-core","terminal-tabs","session-status-row","durability-and-upgrades","install-local","session-creation","process-cleanup","host-operation-waits","hosts-provisioning","direct-agents","session-view","security"]

[[owns]]
path = "crates/farhelm-supervisor/src/terminal_process.rs"
tag = "move"
reason = "what lifecycle verbs read from a host runtime's probe; belongs with hosts"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/host-tag/v1/agent-negative-generation.hex"
tag = "permanent"
reason = "client tag v1 goldens (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/host-tag/v1/agent.hex"
tag = "permanent"
reason = "client tag v1 goldens (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/host-tag/v1/tab-scoped.hex"
tag = "permanent"
reason = "client tag v1 goldens (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/host-tag/v1/tab-unscoped.hex"
tag = "permanent"
reason = "client tag v1 goldens (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm/tests/terminal_host_client.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/terminal_host_registry.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/terminal_host_runtime.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/terminal_host_spawn.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/terminal_host_stop.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/terminal_host_support/mod.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 72 consumer rules across host start, the client tag, liveness, discovery, stop-terminal-hosts, the host runtime and how the verbs read a host; splitting hosts/terminal or stop-terminal-hosts into their own modules is a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "72 rule summaries come to 11.4 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "30 rule summaries come to 4.5 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Terminal hosts

What the rest of the supervisor, the CLI and uninstall may rely on from terminal hosts as the supervisor runs them:
starting a host, its client tag, connecting and judging liveness, ending a host, finding hosts again, the
`stop-terminal-hosts` command, a host terminal's runtime, and how the supervisor's verbs read a host. The host process
itself is `crates/terminal-host`'s (its `crates/terminal-host/SPEC.md`); the user-visible terminal is the terminal-core
part. Agent hosts (`crates/agent-host`) keep their sockets in a directory of their own, `agents` beside `hosts`, and
`stop-terminal-hosts` ends them as it ends terminal hosts.

## Summary

**Starting a host**

- R-12JQZ: The supervisor creates every terminal (agent and tab) in a terminal host, and a directly integrated agent in
  an agent host, and never starts a tmux server; one an earlier supervisor left is ended at startup.
- R-E26KG: A host is started from the supervisor's own executable (never the Mac forwarder) as
  `internal terminal-host --socket <abs path>` (an agent host: `internal agent-host`), with an empty environment and the
  spec on stdin, ready by its first stage's exit status alone.
- R-TSAJ6: The host's own environment is empty: session markers and credentials stay off it, and the child's environment
  travels only in the spec.
- R-M7PMV: A caller may choose the socket name and start the first stage before handing it the spec, recording the
  pinned first-stage process in between.
- R-0P9G7: A host start that does not finish (deadline, first stage killed, failed wait) is never reported as a clean
  refusal.
- R-BTB50: An unfinished spawn kills and reaps the first stage, ends whatever answers at the socket, and returns
  "nothing left" or the socket where something may remain.

**The client tag**

- R-30NDZ: A host's client tag records the session, the role (agent with launch generation, or tab with tab id and
  own-scope flag) and the spawn time in nanoseconds.
- R-263MH: The client tag encoding is permanent: magic `FHTG` plus a version, a shipped version never changes (new
  fields take a new version), and every version keeps golden fixtures.
- R-NFG8B: A supervisor that cannot read a host's tag keeps the host and shows it unavailable, never reclaiming it as an
  orphan.

**Connecting and liveness**

- R-6JZWR: The supervisor's connection to a host always takes the host over from any other client.
- R-K6QFQ: Each host has exactly one owning connection inside the supervisor.
- R-ESHTV: Connect outcomes: a missing socket is gone; refusals are gone only after 3 s of them; `Busy` is retried,
  never gone; anything else unusable (unknown version, malformed, no answer in 5 s) is unavailable.
- R-HQRVS: A socket is never judged gone, and an unavailable host never lacks a pid, while a live same-user process's
  command line ends with `--socket <a path with that socket's name>`.
- R-BXHPM: That process search compares only the socket's file name, whatever the directory's spelling, and its result
  is only a candidate: a signal needs the exact spelling.
- R-0XTY9: Unacknowledged input to a host stays within 256 KiB; input whose fate a disconnect left unknown is reported,
  never resent.

**Ending a host by signal**

- R-J8B55: A host the protocol cannot end gets SIGTERM, then SIGCONT, then SIGKILL after five seconds.
- R-BY6RJ: Each signal goes only to the connection's (or process table's) pid after its start identity is re-read and
  its command line still ends with `--socket <that socket>`.

**Discovery**

- R-QQJMH: Discovery finds a state directory's terminal hosts only by scanning its socket directory (never a stored
  list), identifying each solely by its tag; agent hosts live in a directory of their own that it never scans.
- R-9Q4QD: Host sockets live in `<state dir>/hosts`, agent host sockets in `<state dir>/agents` (each mode 0700); a
  directory there of any other shape, owner or mode, or a symlink, is refused, never repaired.
- R-9K9QQ: A missing socket directory means no hosts; one in a refused shape fails the scan before anything is
  contacted. An agent host, reached by name rather than by scan, is held to the same check before every contact and
  before its recorded first stage is fenced; a refusal leaves it unavailable, never gone: its runtime retries until the
  directory passes again, and its cleanup and launch records wait for it.
- R-VAAC7: Live hosts answered with a tag this build reads, and the scan's connection becomes their owning connection;
  live means attributable, not adoptable.
- R-2BWZ4: Unavailable hosts (may run, but cannot be used or attributed) are left alone: never orphans, their sockets
  never removed.
- R-T7MEZ: In a running supervisor, only gone sockets' files may be removed, re-judging goneness and file identity at
  removal and keeping anything unsettled (`stop-terminal-hosts` uses R-MF7C8 instead).
- R-QGEBR: Discovery socket-file removal runs only in the supervisor holding the state directory's lock, never
  concurrently with its own spawns there (`stop-terminal-hosts` runs without a lock per R-YMW5B).
- R-3CPK9: Discovery never decides to remove a gone socket: in a running supervisor the startup reclaim does for what
  its scan finds and a path that ends a host does for that host's socket (R-JNRMR); `stop-terminal-hosts` removes
  unserved sockets on its own path (R-MF7C8).
- R-35HDX: Discovery skips entries that are not sockets and never touches them.
- R-SS40A: Lookups find an agent's terminal host by launch generation (duplicates are an error, never a guess) and tab
  hosts in creation order; finding nothing proves no host only if nothing was unavailable.
- R-0XRKW: A scan is only for the process holding the state directory's lock, and inside a running supervisor it skips
  the hosts the supervisor drives and every spawn in flight.

**Stopping every host of a state directory**

- R-YQ6Q2: `farhelm internal stop-terminal-hosts --state-dir <dir>` stops every terminal host and agent host of a state
  directory, with no supervisor involved, for uninstall and cleanup.
- R-HEQHN: `<dir>` must be absolute; a relative or empty one is a usage error, refused before anything is looked at.
- R-M3TA9: Hosts are found only as sockets directly in `<dir>/hosts` and `<dir>/agents`, each through one no-follow
  handle; a symlinked, non-directory or unopenable one is refused (nothing in it is contacted), the other directory's
  hosts are still stopped, and the refusal fails the run.
- R-B2T5W: Each host is connected through a separate client that speaks a fixed version-1 codec (not the terminal
  client's codec), taking over and offering protocol version 1, and sent `Shutdown`, falling back to the verified signal
  when it does not answer, stays busy, welcomes another version, or does not end.
- R-MF7C8: A socket nothing serves counts as stopped, and a gone host's leftover socket file is removed.
- R-SCC4F: A host counts as stopped only once its process is seen gone (or its socket file, where no process is named)
  or nothing serves its socket; `Goodbye` or a closed connection is not enough.
- R-WYZGZ: The command handles all hosts at once.
- R-1P4FF: The command takes at most 30 s: at most 29 to find and stop hosts (unfinished work counts as unconfirmed),
  then at most 1 s for its stderr report (exception in detail).
- R-0AP6W: The command writes nothing to stdout; stderr has one line per host for people and logs, which nothing may
  parse.
- R-YMW5B: The command ends the hosts and nothing else, and takes no lock: a supervisor still running there loses its
  hosts.
- R-ZRHFN: Exit 0 means exactly: every host found directly in `<dir>/hosts` or `<dir>/agents` was confirmed stopped and
  both directories were listed whole (or are absent).
- R-QBMNZ: Exit codes: 1 = a host unconfirmed or the listing refused or incomplete; 2 = usage error (also from a
  `farhelm` without the command); anything else = a failure of the command.
- R-R8SFF: A caller runs the command only when `<dir>/hosts` or `<dir>/agents` exists; every `farhelm` that can create
  either directory has the command, and stops what is in it.
- R-Y439T: The command line and its exit-0 meaning are a stable cross-version surface: later releases keep them, may
  strengthen exit 0, never weaken it.
- R-W4Y7P: Accepted: through another spelling of the state directory, a host that cannot take `Shutdown` stays
  unconfirmed, since the signal needs the exact spelling.
- R-70EK9: Accepted: a host whose socket file was deleted by hand is not found (on Linux a running unit's stop still
  ends it).

**A host terminal's runtime**

- R-GQ33G: The runtime reads the journal from the start and restores the stored snapshot before adoption returns, so an
  unrestorable host never looks usable.
- R-WSNBK: For a freshly spawned host journaled output is live (early queries answered) except what `delivered_end` says
  a client was already sent; for a host that ran before, output journaled before adoption is replay under the replay
  policy.
- R-PXT0D: Input is sent whole, in order and never resent; input in flight at a connection loss is reported unknown, and
  caller input asked for before the loss is reported not sent.
- R-AYC5X: Each input carries an epoch that moves once per connection that lost caller input; one-off input takes its
  call's epoch and a paste's parts share their input sequence's, so no part asked for after a loss is written, even
  unreceipted.
- R-VE2JB: A paste reaches the runtime whole (at most 8 MiB) and is queued as all its `Input`s in one turn, so nothing
  lands between its pieces.
- R-9GHMZ: Pastes waiting for the runtime share an 8 MiB budget per terminal, held from before queueing until the last
  piece is sent.
- R-NJAEC: A connection answered by a different process than the adopted host makes the terminal unavailable as
  replaced, naming the adopted process.
- R-GC6C3: A dropped connection to a live host resumes from the processed position (nothing fed twice); three reconnects
  within a minute make the terminal unavailable.
- R-4ZJMK: Unavailable ends a runtime, not a host: for a reason that can pass, the host is retried while the supervisor
  runs, as is one startup could not adopt.
- R-SMVSX: A host terminal counts as exited only once the stream's exit record (sent after the drained output) is
  processed; every exit, end or loss also goes to one shared notifier.
- R-0FBN9: Clipboard writes reach notice subscribers only from live output; bells, titles and primary-selection writes
  stay out of that backlog; a slow viewer's backlog drops its oldest (logged).
- R-P686G: Every emulator replacement and every size-changing resize goes through one place and is counted under the
  emulator's lock, so a viewer's grid stream knows to resend history.
- R-Z2KD2: The terminal status carries the program's modes and size as of each change, so viewer input is encoded
  without touching the emulator.
- R-01600: An orderly stop asks for a checkpoint within a deadline; a tail under the stop threshold (normally 1 MiB) is
  left for replay, and an unclean position takes no snapshot (exceptions in detail).

**How the supervisor's verbs use a host**

- R-T7E3N: Every create, tab open and Restart makes a host terminal (a directly integrated agent's create and Restart an
  agent host), which a restarted supervisor finds again, using the matching launch record for an agent host awaiting
  address confirmation (R-1PMHJ).
- R-8570K: Restart replaces the agent's host with a new one (an agent host's with a new agent host), starts a
  terminal-less session in a new empty host, and leaves tab hosts as they are.
- R-JDZK3: Status reads a host as: running child = live, processed exit record = exit with its code, ended host = gone,
  unreadable host = unattributed.
- R-NNGTQ: An unreadable host records nothing durable and leaves an unsettled session unknown. Stop, Restart, prompts
  and guarded Delete refuse; every Delete refuses, before teardown, a recorded agent host no runtime holds with a
  foreign or unreadable tag, and one whose tag the session's runtime found foreign or cannot read. A no-tabs Delete can
  use an adopted main host's pin or settle a main placeholder's socket.
- R-ZF624: The ticker samples a host's screen and title only after the runtime has caught up with the host's journal;
  the shared notifier wakes the reap pass so exits are recorded promptly.
- R-KQHJK: Stop, Restart and Delete take their kill root from the host's child (a terminal host's, or a directly
  integrated agent's agent host's) as pinned at adoption or over a recorded host's verified connection, re-checked
  against the process table, also when only that child still runs; a host never read to pin it gives no root (R-JTD92).
- R-EXVER: The host carries no session marker and is outside the launch's scope, so Stop leaves the host running and
  showing the final screen.
- R-2SM19: A launch that never started is classified, and quoted from the emulator's screen (a directly integrated
  agent's from its stderr), only after the host's exit record has been processed.
- R-VH7R6: A Stop that finds the child gone waits two seconds for the exit record, else records a plain exit; the shim's
  own failure report is recorded at once without a screen quote.
- R-TN3Y6: A hook report is anchored at the host's child; before the session's entry is published it waits for a later
  pass instead of being refused.
- R-21907: Prompts to a terminal agent read bracketed-paste mode from the emulator only after the runtime caught up with
  the journal; until then, after a restart, a prompt is refused.
- R-9FAC1: A prompt is sent as one paste then a submit through the same input sequence; input written between the two
  lands in the prompt (accepted).
- R-CXYPQ: The orderly stop's hold wait decides whether a host terminal is held by comparing the host's "held" mark with
  the child's pid; a directly integrated agent's agent host follows R-PZH2F instead.
- R-7GRHV: An attach from a client that cannot show grids is refused permanently with `InvalidRequest`; a grid-capable
  client gets a grid stream, and an attach to a directly integrated agent's surface a direct-agent stream.

## Rules

### R-12JQZ: Every terminal is in a host

Beyond R-XSEK7: a supervisor creates every terminal (agent and tab) in a terminal host and never starts a tmux server.
Every create starts its agent in a terminal host (`crates/farhelm-supervisor/src/service/core/host_launch.rs`), or, for
a directly integrated agent, in an agent host (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`), and a new
tab opens in a terminal host of its own (R-MT8AT), in either kind of session. A private tmux server an earlier
supervisor left behind is ended at startup (R-X6Y2C).

enforced_by: test:crates/farhelm/tests/e2e/host_processes.rs::a_bare_supervisor_run_creates_agents_and_tabs_in_hosts,
test:crates/farhelm/tests/e2e/host_processes.rs::a_supervisor_with_only_new_terminals_runs_no_tmux

### R-E26KG: How a host is started

Starting a host runs the supervisor's own executable (`/proc/self/exe` on Linux, which stays the running build through
an update's rename; its own program on the Mac, the versioned one when run by the desktop app, never the forwarder) as
`internal terminal-host --socket <path>`, or `internal agent-host --socket <path>` for an agent host (the path made
absolute), with an empty environment, writes the child spec to its stdin, and takes readiness from its first stage's
exit status alone.

enforced_by: test:spawn.rs::the_first_stage_gets_the_socket_alone_an_empty_environment_and_the_spec,
test:spawn.rs::a_relative_state_directory_gives_an_absolute_socket,
test:spawn.rs::the_host_program_is_the_running_executable, test:spawn.rs::readiness_does_not_wait_for_stderr_to_close,
review

### R-TSAJ6: The host's environment is empty

The empty environment keeps the session markers that Stop's sweep searches for, and any credential, off the host; the
child's environment travels only in the spec.

Why: Stop's sweep must never find (and kill) a host, and credentials must not sit in a long-lived readable environment.

enforced_by:
test:crates/farhelm/tests/terminal_host_spawn.rs::the_host_carries_no_markers_and_no_credential_but_its_child_does,
test:spawn.rs::the_first_stage_gets_the_socket_alone_an_empty_environment_and_the_spec

### R-M7PMV: Starting the first stage apart from the spec

A caller may choose the socket name itself and start the first stage apart from giving it the spec, which the first
stage needs whole before it starts anything: in between it learns the first stage's process, pinned to its start
identity, and can record it (R-RDTSP).

enforced_by: test:spawn.rs::a_started_first_stage_is_pinned_and_given_nothing_until_finished

### R-0P9G7: An unfinished start is never a clean refusal

A start that does not finish (the deadline, a first stage killed by a signal, a failed wait) is never reported as a
clean refusal.

Why: the host may have reported ready just before, and a tab found later by its tag would pass for one the user was told
never opened.

enforced_by: test:spawn.rs::a_first_stage_that_never_reports_is_killed_at_the_deadline,
test:spawn.rs::a_first_stage_killed_by_a_signal_is_an_unfinished_start

### R-BTB50: What an unfinished spawn leaves

The spawn kills and reaps the first stage, ends whatever answers at the socket (a second stage that has not reported yet
ends itself when its report finds no reader), and returns either "nothing left" or the socket where something may
remain.

enforced_by: test:spawn.rs::an_unfinished_start_ends_a_host_that_answers,
test:spawn.rs::an_unfinished_start_whose_socket_stays_may_remain

### R-30NDZ: What the tag records

The client tag records the session, the role (agent with its launch generation, or tab with its tab id and whether it
runs in its own scope) and the spawn time in nanoseconds, which orders a session's tabs without new persistence. The
layout is in `crates/farhelm-supervisor/src/hosts/tag.rs`.

enforced_by: test:tag.rs::version_one_tags_match_the_golden_fixtures,
test:tag.rs::the_creation_stamp_is_nanoseconds_since_the_epoch

### R-263MH: The tag encoding is permanent

Beyond R-57NB0: every tag starts with the magic `FHTG` and a version, a shipped version never changes (new fields take a
new version), and every version keeps golden fixtures in `crates/farhelm-supervisor/tests/fixtures/host-tag/`.

Why: a host keeps its tag across every update.

enforced_by: test:tag.rs::version_one_tags_match_the_golden_fixtures, test:tag.rs::an_unknown_version_is_unreadable

### R-NFG8B: An unreadable tag keeps its host

A supervisor that cannot read a tag (another version, not Farhelm's, malformed) keeps the host and shows it as
unavailable, never reclaiming it as an orphan.

enforced_by: test:tag.rs::foreign_and_malformed_tags_are_unreadable,
test:registry/tests.rs::a_mixed_directory_is_sorted_into_its_classes, review

### R-6JZWR: Always take over

Connecting (`crates/farhelm-supervisor/src/hosts/client.rs`) always takes over the host's connection.

Why: the supervisor holds its state directory's lock, so any other client is a stale one, and refusing would lock a
restarted supervisor out of its own terminals.

enforced_by: test:crates/farhelm/tests/terminal_host_client.rs::a_client_takes_over_and_knows_its_host

### R-K6QFQ: One owning connection

Each host has one owning connection inside the supervisor.

Why: a second connection takes the host over from the first without notice.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_ended_agent_delete_refuses_an_earlier_run_still_alive_in_its_agent_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_run_delete_refuses_an_earlier_run_still_alive_with_or_without_tabs,
review

### R-ESHTV: Outcome classes at connect

A connection ends in one of three classes. A missing socket file is gone; a socket that refuses every connection is gone
only after three seconds of refusals (on macOS a live host with a full backlog refuses too). `Busy` is retried and is
never gone. Anything else that cannot be used (a protocol version the supervisor does not speak, a malformed answer, no
answer within five seconds) is unavailable: the host may be running, so it is left alone.

enforced_by: test:client/tests.rs::a_missing_socket_is_gone_without_retries,
test:client/tests.rs::a_refusing_socket_is_gone_only_after_the_refusal_window,
test:client/tests.rs::a_busy_host_is_retried_and_never_gone, test:client/tests.rs::incompatible_answers_are_unavailable,
test:client/tests.rs::a_silent_host_times_out_naming_its_peer

### R-HQRVS: Never gone while a process serves the socket

A socket is never judged gone, and an unavailable host never lacks a pid, while the process table shows a live process
of the same user whose command line ends with `--socket <an absolute path with that socket's file name>` (rows the walk
cannot read, and command lines that cannot be read, are passed over).

Why: a stopped or wedged host stops accepting; connections that time out fill its backlog, after which Linux answers
`EAGAIN` and macOS refuses, as if nothing listened.

enforced_by:
test:crates/farhelm/tests/terminal_host_client.rs::a_stopped_host_with_a_full_backlog_is_found_by_its_process,
test:process.rs::the_process_serving_a_socket_is_found_by_its_command_line

### R-BXHPM: The process search is by file name

Only the file name is compared there, whatever the spelling of its directory (a symlinked home, `/tmp` against
`/private/tmp`). Such a process is only a candidate: a signal (R-BY6RJ) needs the exact spelling.

Why: the name is 40 random bits, and a false match can only make a socket unavailable rather than gone.

enforced_by: test:process.rs::another_spelling_finds_the_process_but_never_signals_it

### R-0XTY9: The unacknowledged-input bound

Unacknowledged input stays within 256 KiB, a quarter of what the host holds before it stops reading its client; input
whose fate a disconnect left unknown is reported, never resent.

Why: so a program that stops reading never holds back snapshots, resizes or shutdown.

enforced_by: test:client/tests.rs::unacknowledged_input_stays_within_the_window,
test:crates/farhelm/tests/terminal_host_client.rs::input_is_never_resent_after_a_disconnect

### R-J8B55: Ending a host the protocol cannot end

Ending a host the protocol cannot end (wedged, stopped, or speaking another version) is a SIGTERM, followed by a SIGCONT
so that a stopped host acts on it, and after five seconds a SIGKILL.

Why: a host only notes SIGTERM for its event loop, and a wedged loop never looks.

enforced_by: test:process.rs::a_stopped_host_is_terminated_with_sigterm_and_sigcont,
test:process.rs::a_host_that_does_not_act_on_sigterm_is_killed

### R-BY6RJ: Verified signals

Each signal goes only to the pid from the connection (or the process table) after its start identity has been re-read
and its command line still ends with `--socket <that socket>` (`crates/farhelm-supervisor/src/hosts/process.rs`).

enforced_by: test:process.rs::a_process_naming_another_socket_is_not_signalled,
test:process.rs::another_start_identity_is_already_gone,
test:crates/farhelm/tests/terminal_host_client.rs::a_stopped_host_times_out_and_is_terminated_after_its_identity_is_checked

### R-QQJMH: Discovery is by scan and tag

Discovery (`crates/farhelm-supervisor/src/hosts/registry.rs`) finds a state directory's hosts again by scanning its
socket directory, never by a stored list: it connects to every socket there, reads each host's `Info` and decodes its
tag, and identifies hosts only by their tags. Agent hosts' sockets are in `<state>/agents/`, so discovery never connects
to one: a connection would take an agent host over from its runtime. A runtime finds its agent host by the recorded
address or, while confirmation is pending and the address is empty, by the matching launch record (R-1PMHJ). Only the
startup reclaim scans the agent directory (R-45HRB).

enforced_by: test:crates/farhelm/tests/terminal_host_registry.rs::a_scan_of_real_hosts_finds_them_by_their_tags,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_never_takes_another_launchs_host_for_an_unconfirmed_launch

### R-9Q4QD: The private socket directories

Host sockets live in `<state dir>/hosts`, created with mode 0700, and agent host sockets in `<state dir>/agents`, held
to the same rules. A directory there that is not exactly 0700, belongs to another user, or is not a directory (a symlink
included) is refused, not repaired.

Why: its permissions are the only boundary a host has, and a looser one may already have let someone in.

enforced_by: test:dir.rs::a_missing_directory_is_created_private_and_an_existing_one_is_kept,
test:dir.rs::a_directory_with_other_permissions_is_refused, test:dir.rs::a_file_or_symlink_at_the_name_is_refused,
test:dir.rs::a_directory_owned_by_someone_else_is_refused, test:dir.rs::the_agents_directory_is_held_to_the_same_rules,
test:dir.rs::an_agent_sockets_directory_is_checked_before_contact

### R-9K9QQ: The socket directory's shape

A missing socket directory means no hosts; one in a refused shape (R-9Q4QD) fails the scan before anything is contacted.

An agent host is reached by name rather than by scan: by a row's address or a launch record. It is held to the same
check before every contact: a direct agent runtime's first connection and every reconnect, resolving a launch record's
socket, ending a host, and fencing a recorded first stage. A refusal leaves the host unavailable, never gone: the
runtime keeps retrying and connects once the directory is private again, and cleanup obligations and launch records are
kept.

Why: a socket others could have placed there may not be the supervisor's own, and the agent host's client cannot tell
who listens. Reading a refusal as a gone host would show a session as exited, or drop its cleanup, while its agent may
still run.

enforced_by: test:registry/tests.rs::a_state_directory_without_hosts_has_none,
test:registry/tests.rs::a_socket_directory_with_wrong_permissions_fails_the_scan,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_agent_socket_is_found_only_in_a_private_directory,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_leaves_a_direct_agent_unavailable_while_its_socket_directory_is_refused,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_session_behind_a_refused_socket_directory_is_kept_until_the_directory_passes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_socket_directory_reason_tells_an_unreadable_directory_from_a_refused_one,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::reading_deferred_output_again_checks_the_socket_folder_first,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::a_failed_direct_restarts_cleanup_waits_while_the_agents_directory_is_refused

### R-VAAC7: Live hosts

Live hosts answered with a tag this build reads; the scan's connection becomes the host's owning connection, so the
caller adopts it rather than reconnecting. Live means attributable, not adoptable: a host whose snapshot record this
build cannot decode is live to the scan, and its adopter then treats it as unavailable.

enforced_by: test:registry/tests.rs::taking_a_live_host_hands_over_its_connection,
test:registry/tests.rs::a_mixed_directory_is_sorted_into_its_classes

### R-2BWZ4: Unavailable hosts are left alone

Unavailable hosts may be running but cannot be used or attributed (another protocol version, no answer, busy, no `Info`,
a tag of an unknown version, not Farhelm's or malformed): they are left as they are, never treated as orphans and never
have their sockets removed.

Why: a newer supervisor may own them and come back after a downgrade.

enforced_by: test:registry/tests.rs::a_mixed_directory_is_sorted_into_its_classes, review

### R-T7MEZ: Removing a gone socket's file

Inside a running supervisor, gone sockets are the ones nothing listens on, by the client's rules (R-ESHTV, R-HQRVS), and
are the only ones whose files may be removed, whichever path removes them. The removal does not trust the scan, nor the
file's device and inode, which a socket bound after the old file was unlinked can reuse: at removal it judges the socket
gone again (plain connections without `Hello` refused for the whole refusal window, then no live process naming the
socket on its command line, which also covers a host between its `bind` and its `listen`), and only then unlinks the
file, if it still has the identity the scan listed. Anything it cannot settle (a failed or slow process search) keeps
the file.

enforced_by: test:registry/tests.rs::a_gone_socket_is_removed_while_it_is_still_gone,
test:registry/tests.rs::a_listening_socket_with_the_old_inode_is_never_removed,
test:registry/tests.rs::a_socket_a_process_names_is_never_removed

### R-QGEBR: Removal needs the state directory's lock

What remains is the moment between that check and the unlink; it is closed by a precondition, not a mechanism: removal
runs only in the supervisor holding the state directory's lock, never concurrently with one of its own spawns in that
directory. `stop-terminal-hosts` takes no lock (R-YMW5B) and removes a stopped host's leftover socket on its own terms
(R-MF7C8).

enforced_by: review

### R-3CPK9: Discovery does not decide removal

Discovery reports gone sockets and removes none on its own. In a running supervisor, the startup reclaim decides when to
remove the gone sockets its scan finds, and a path that ends a host (such as a create, Restart, closing a tab or a
failed tab open, ending a direct agent, Delete, or reload's ending of a superseded host, R-SC37A) removes that host's
socket once it is gone (R-JNRMR); every such removal follows R-T7MEZ. `stop-terminal-hosts` removes unserved sockets on
its own path (R-MF7C8).

enforced_by: review

### R-35HDX: Non-sockets are skipped

enforced_by: test:registry/tests.rs::a_mixed_directory_is_sorted_into_its_classes, review

### R-SS40A: Lookups

Lookups find a session's agent terminal host by launch generation (two live hosts claiming the same launch are an error
for the caller to resolve, never a guess) and its tab hosts in creation-stamp order, flagging a tab id that more than
one host carries. A directly integrated agent's agent host is not a terminal host, and no lookup here finds it. Lookups
see live hosts only, so finding nothing proves a session has no host only when nothing was unavailable.

enforced_by: test:registry/tests.rs::two_hosts_claiming_one_agent_launch_are_an_error,
test:registry/tests.rs::tabs_come_in_creation_order_and_duplicate_ids_are_flagged

### R-0XRKW: Who may scan

A scan takes over every host it reaches, which cuts off any other client, so it is only for the process holding the
state directory's lock. Inside a running supervisor it must skip both the hosts the supervisor drives and every spawn in
flight (a spawn's socket is connectable before the spawn returns), by serializing scans with spawns or by reserving a
spawn's socket name before the host binds it.

enforced_by: test:registry/tests.rs::sockets_the_caller_owns_are_not_contacted,
test:registry/tests.rs::a_scan_restricted_to_some_names_contacts_only_those, review

### R-YQ6Q2: The stop-terminal-hosts command

Stopping every host of a state directory is `farhelm internal stop-terminal-hosts --state-dir <dir>`
(`crates/farhelm-supervisor/src/hosts/stop.rs`), for removing an install or cleaning one up with no supervisor involved.
It stops agent hosts too, with the same procedure: their connection frames are the terminal host's (R-6Z86Z). The name
predates agent hosts and stays, as the stable surface it is (R-Y439T).

enforced_by:
test:crates/farhelm/tests/terminal_host_stop.rs::live_hosts_are_shut_down_and_their_programs_get_the_hangup,
test:crates/farhelm/tests/terminal_host_stop.rs::agent_hosts_are_stopped_beside_terminal_hosts

### R-HEQHN: The state directory must be absolute

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::a_relative_or_empty_state_directory_is_a_usage_error

### R-M3TA9: Hosts are found by place

The command finds hosts by place: the sockets directly inside `<dir>/hosts` and `<dir>/agents`, each listed through one
handle opened without following a symlink, which is also the handle a leftover socket file is removed through. A
directory that is a symlink or not a directory, or that cannot be opened, is refused and nothing it leads to is
contacted; the other directory's hosts are still stopped, and the refusal fails the run.

Why: following it could reach another state directory's hosts.

enforced_by: test:stop.rs::only_sockets_directly_inside_are_hosts,
test:stop.rs::a_symlinked_socket_directory_is_not_followed, test:stop.rs::an_unreadable_socket_directory_fails,
test:crates/farhelm/tests/terminal_host_stop.rs::a_symlinked_socket_directory_leads_nowhere,
test:stop.rs::sockets_in_the_agents_directory_are_hosts_too,
test:stop.rs::a_refused_agents_directory_fails_but_hosts_are_still_stopped

### R-B2T5W: Shutdown, then the verified signal

For each socket it connects with take-over, offering protocol version 1 whatever version this build's terminal host
speaks, and sends `Shutdown`; it falls back to the verified signal (R-J8B55, R-BY6RJ) for a host that does not answer,
stays busy, welcomes any version other than 1, or took `Shutdown` and did not end. Version 1 because `Hello` offering it
then `Shutdown` is the exchange every version of both hosts answers alike: the terminal host keeps the encodings of
everything before `Welcome` fixed forever, answers with the lower of the two versions, and only grows its protocol
(`crates/terminal-host/SPEC.md`, "Connections and version negotiation", "Change policy"), and the agent host pins the
whole exchange in version-1 encodings (`crates/agent-host/CONTRACT.md`, R-6Z86Z). The exchange goes through a client of
its own with a fixed version-1 codec, not the terminal client's connection, whose codec follows this build's protocol
version: a stop path tied to that codec would stop reaching hosts once a later version changed it.

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::a_stopped_host_is_ended_by_the_verified_signal,
test:stop.rs::a_listener_that_is_not_a_host_is_not_signalled,
test:stop.rs::an_acknowledged_shutdown_without_an_end_is_unconfirmed,
test:stop.rs::the_stop_path_offers_lifecycle_version_one, test:stop.rs::a_welcome_for_another_version_gets_no_shutdown,
test:lifecycle.rs::the_fixed_codec_is_the_hosts_lifecycle_exchange

### R-MF7C8: Unserved sockets

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::a_killed_hosts_socket_file_is_removed

### R-SCC4F: What counts as stopped

A host counts as stopped only once its process is seen gone (its socket file, when the platform names no process), or
nothing serves its socket: a `Goodbye` or a closed connection is not enough, and nor is a signal's candidate turning out
already gone (it may have been an unrelated process with a socket of the same name elsewhere) until the socket is judged
gone too.

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::a_goodbye_without_an_end_fails_the_run,
test:stop.rs::an_ended_candidate_confirms_nothing_while_the_socket_is_served

### R-WYZGZ: Hosts are handled concurrently

enforced_by: review

### R-1P4FF: The command's time budget

The whole command takes at most 30 seconds: finding and stopping the hosts at most 29, after which a listing not
finished, or a host still being handled, counts as not confirmed; then at most one second for its report on stderr,
which it gives up on rather than wait for a reader that stopped reading.

Exception: in the Mac app's version layout, the version hold every `farhelm` command takes first (R-6XA7Y) can add its
own wait of up to five seconds before that.

enforced_by: test:stop.rs::the_budget_bounds_the_run, test:stop.rs::a_stalled_search_is_given_up_on_at_the_budget,
test:stop.rs::the_report_is_given_up_on_when_nobody_reads_it,
test:crates/farhelm/tests/terminal_host_stop.rs::an_undrained_stderr_does_not_hold_the_exit

### R-0AP6W: Output nobody parses

enforced_by: review

### R-YMW5B: It ends the hosts and nothing else

The programs in terminal hosts get the terminal's hangup, and those in agent hosts what an ending agent host gives them,
end of file on stdin, a broken pipe on output and SIGHUP (`crates/agent-host/CONTRACT.md`, R-QKWRB); descendants that
outlive either are left to the session's scope or the supervisor's unit. The command takes no lock, so a supervisor
still running there loses its hosts.

enforced_by:
test:crates/farhelm/tests/terminal_host_stop.rs::live_hosts_are_shut_down_and_their_programs_get_the_hangup, review

### R-ZRHFN: What exit 0 means

Exit status 0 is the only success, and all it means is this: every host whose socket the listing found directly in
`<dir>/hosts` or `<dir>/agents` was confirmed stopped, and each of the two was listed whole as a real directory (or does
not exist). Each directory is listed once, so a host that a supervisor still running there starts afterwards is not
covered; callers stop the supervisor first.

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::a_missing_directory_succeeds_at_once,
test:crates/farhelm/tests/terminal_host_stop.rs::an_unconfirmed_host_fails_the_run_and_others_still_stop

### R-QBMNZ: The other exit statuses

Anything other than 0 means a host may still run: 1 when one could not be confirmed stopped or the listing was refused
or incomplete, 2 for a usage error, and anything else (such as a panic's 101) for a failure of the command itself. A
`farhelm` from before the command also exits 2, as for any unknown subcommand, so a caller never reads 2 as "no hosts".

enforced_by: test:crates/farhelm/tests/terminal_host_stop.rs::an_unconfirmed_host_fails_the_run_and_others_still_stop,
test:crates/farhelm/tests/terminal_host_stop.rs::a_relative_or_empty_state_directory_is_a_usage_error, review

### R-R8SFF: When a caller runs the command

A caller decides whether to run the command by whether `<dir>/hosts` or `<dir>/agents` exists: every `farhelm` that can
create either directory has the command, and every one that can create `agents` stops the hosts in it. A state directory
with agent hosts and no `hosts` therefore still runs the command.

enforced_by: review

### R-Y439T: A stable cross-version surface

Beyond R-MAH6H: this command line and that meaning of exit status 0 are a stable surface, so every later release keeps
accepting this spelling with this meaning, under the running-sessions compatibility rules (R-A2BX8): new spellings
beside old ones, never a new meaning for an old one; a later release may make exit 0 stronger, never weaker.

Why: a newer helm runs the command on remote hosts whose installed `farhelm` may be older than itself.

enforced_by: review

### R-W4Y7P: Another spelling of the state directory

Accepted gap: through another spelling of the state directory than the supervisor used (a symlink to it), a live host
still stops through the protocol, but one that cannot take `Shutdown` stays unconfirmed, since the signal needs the
exact spelling.

enforced_by:
test:crates/farhelm/tests/terminal_host_stop.rs::a_state_directory_given_through_a_symlink_stops_only_what_answers

### R-70EK9: A socket deleted by hand

Accepted gap: a host whose socket file was deleted by hand inside an intact `hosts` or `agents` directory is not found.
On Linux the remote uninstall's stop of the supervisor's unit ends such hosts with the unit's control group while the
unit is still running; a host left behind by a unit that was already inactive or failed, with its socket deleted by
hand, is not found.

enforced_by: review

### R-GQ33G: Restore before adoption returns

The runtime (`crates/farhelm-supervisor/src/hosts/terminal.rs`) reads the host's journal from the start, restores the
stored snapshot record before adoption returns (so a host whose snapshot cannot be restored is never a terminal that
looks usable), and feeds the rest.

enforced_by: test:crates/farhelm/tests/terminal_host_runtime.rs::a_large_seed_is_restored_before_adoption_returns,
test:terminal/tests.rs::a_snapshot_that_does_not_restore_makes_the_host_unavailable,
test:terminal/tests.rs::a_snapshot_record_is_restored_once

### R-WSNBK: Fresh and recovered adoption

For a host the supervisor has just spawned, everything is live, so the program's first queries are answered even when it
asked before the supervisor connected; output the host's `delivered_end` says some client was already sent is replay all
the same. For a host that ran before, what was journaled before adoption is replay, under the replay policy (R-P2FQD).

enforced_by: test:terminal/tests.rs::a_fresh_adoption_answers_what_was_journaled_before_it,
test:terminal/tests.rs::a_fresh_adoption_replays_what_a_client_was_sent,
test:terminal/tests.rs::a_recovered_adoption_answers_only_what_no_supervisor_saw

### R-PXT0D: Input is never resent

Input is sent whole and in order and never resent; input in flight when a connection ends is reported as unknown, and
caller input asked for before that loss is reported not sent rather than written after the hole.

enforced_by: test:terminal/tests.rs::input_fates_follow_acknowledgements_and_nothing_is_resent,
test:terminal/tests.rs::nothing_is_written_after_input_lost_with_a_connection,
test:terminal/tests.rs::input_cut_off_while_written_is_unknown

### R-AYC5X: Input epochs

Each input carries an epoch, which a connection that lost caller input moves on once: a one-off input takes the epoch of
its call, and the parts of a paste sent through one input sequence share the sequence's, so no part asked for after a
loss is written even when the sender never waited for a receipt.

enforced_by: test:terminal/tests.rs::a_sequence_sends_nothing_after_input_lost_with_a_connection,
test:terminal/tests.rs::nothing_is_written_after_input_lost_with_a_connection

### R-VE2JB: A paste goes in whole

A paste reaches the runtime whole, as one request of at most 8 MiB, which it queues as all of its `Input`s in one turn,
so that nothing lands between them: another producer's input waits for them, and the runtime's answers to the program's
queries queue behind them.

enforced_by: test:terminal/tests.rs::a_paste_goes_out_whole_and_is_closed_after_a_loss,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::answers_and_other_input_never_land_inside_a_paste

### R-9GHMZ: The per-terminal paste budget

Pastes waiting for the runtime share a budget of 8 MiB per terminal, from before one enters its queue until its last
piece is sent, so pastes left by ended attachments cannot pile up.

enforced_by: test:terminal/tests.rs::pastes_wait_for_the_terminal_paste_budget,
test:terminal/tests.rs::an_aborted_runtime_refuses_a_paste_waiting_for_the_budget

### R-NJAEC: Another process at the socket

A connection that a different process than the adopted host answers is never named as the host's: the terminal becomes
unavailable as replaced, naming the adopted process.

enforced_by: test:terminal/tests.rs::a_reconnect_to_another_process_is_replaced

### R-GC6C3: Reconnects

A connection that ends while the host answers is resumed from the position processed, so nothing is fed twice, and the
latest size asked for is sent again if the host reports another. After three reconnects within a minute the terminal is
made unavailable rather than fight whoever keeps taking the host over.

enforced_by: test:terminal/tests.rs::a_dropped_connection_resumes_where_processing_stopped,
test:terminal/tests.rs::a_resize_lost_with_a_connection_is_sent_again,
test:terminal/tests.rs::a_connection_that_keeps_ending_makes_the_terminal_unavailable

### R-4ZJMK: Unavailable ends a runtime, not a host

Unavailable ends a runtime, not a host's chances: for a reason that can pass (a timed-out connect, a host briefly
stopped, a connection that kept ending), the host is retried while the supervisor runs, as is one startup could not
adopt (re-adoption, R-WQRM7).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_recovers_a_midlife_timeout_on_the_liveness_wake,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_leaves_a_nonpassing_midlife_reason_alone

### R-SMVSX: Exit only after the exit record

A terminal counts as exited only once the stream's exit record is processed, which the host sends after the child's
drained output, so whatever acts on the exit reads the final screen. Every exit, end or loss of a host terminal is also
sent to one shared notifier, so one task can wait on every exit.

enforced_by: test:terminal/tests.rs::an_exit_from_info_is_announced_only_with_its_record,
test:terminal/tests.rs::the_childs_exit_ends_its_root_and_is_announced,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminal_holds_its_final_state_only_once_its_exit_record_arrives

### R-0FBN9: Clipboard notices

Writes to the clipboard reach notice subscribers only from live output, so the user never sees one twice. Bells, title
changes and primary-selection writes stay out of its backlog so they cannot push a copy out. Each viewer attachment
subscribes on its own, gets each clipboard write, and if its short backlog fills, loses the oldest (logged) rather than
holding the terminal up.

enforced_by: test:terminal/tests.rs::notices_fan_out_and_a_lagging_subscription_loses_the_oldest,
test:terminal/tests.rs::notices_are_kept_for_nobody_and_end_with_the_runtime

### R-P686G: History changes are counted

Every replacement of the emulator (a restored snapshot) goes through one place and is counted under the emulator's lock,
beside the gap's history-trimmed mark, and so is every resize that changes the size (a resize reflows history without
replacing the emulator), so that a viewer's grid stream reading the emulator can tell that its history must be sent
again (R-ARNEJ).

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_resize_resets_the_viewers_history,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::an_erasure_and_a_restore_reset_the_viewers_history,
review

### R-Z2KD2: The status carries modes and size

The status carries the program's modes and the terminal's size as of each change, so that a viewer's input is encoded
without touching the emulator.

enforced_by: test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::input_does_not_wait_on_the_emulator,
review

### R-01600: The orderly stop's checkpoint

An orderly stop asks for a checkpoint within a deadline that bounds the encode and the host's answer. A processed output
tail below the stop policy's threshold (normally 1 MiB) is left for recovery to replay without an encode, including when
an automatic checkpoint shortened it after the stop queued the request. Otherwise a snapshot is taken where the terminal
is if it is clean there, else none, so that the host keeps its last accepted snapshot and the tail after it, which a
recovery replays. An encode the deadline cuts short is finished and sent as an ordinary checkpoint, unless the runtime
is stopped first, which cancels every encode it runs (the encoder gives up between rows, keeping nothing).

enforced_by: test:terminal/checkpoint.rs::the_stop_threshold_leaves_small_tails_for_recovery,
test:terminal/tests.rs::checkpoint_now_takes_a_clean_snapshot_or_keeps_the_previous,
test:terminal/tests.rs::checkpoint_now_skips_small_tails_and_encodes_at_the_threshold,
test:terminal/tests.rs::checkpoint_now_rechecks_the_tail_after_an_automatic_encode,
test:terminal/tests.rs::an_orderly_checkpoint_keeps_its_deadline_while_the_encode_runs

### R-T7E3N: Every terminal is found again

Every create, tab open and Restart makes a host terminal, and a restarted supervisor finds each of them again (R-XSEK7).
A directly integrated agent's create and Restart make an agent host instead, which a restarted supervisor finds again
using the recorded address or, while confirmation is pending and the address is empty, the matching launch record
(R-1PMHJ).

enforced_by: test:crates/farhelm/tests/e2e/host_processes.rs::a_bare_supervisor_run_creates_agents_and_tabs_in_hosts,
test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_an_orderly_supervisor_restart,
test:crates/farhelm/tests/e2e/host_processes.rs::a_host_agent_survives_a_killed_supervisor,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt

### R-8570K: Restart and hosts

A Restart replaces the agent's host with a new host (R-VYRDE), starts a session that has no terminal (including one
whose old terminal was ended at startup) in a new, empty host, and leaves the session's tab hosts as they are. A
directly integrated agent's Restart replaces its agent host with a new agent host carrying the old transcript (R-BQ832).

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_of_a_host_agent_stops_its_tree_before_a_new_host_starts,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_terminal_less_host_row_restarts_in_a_host_never_in_tmux,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_of_a_host_agent_keeps_its_host_tabs,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart

### R-JDZK3: How status reads a host

Status reads three classes of evidence from a host terminal: a running child is live; a processed exit record is an
exit, with its exit code; a host that has ended is gone. A host that cannot be read is unattributed (neither live,
exited nor gone).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_terminals_status_follows_its_runtime_and_records_the_exit_code,
test:crates/farhelm/tests/e2e/host_terminals.rs::a_host_agents_exit_is_recorded_once_its_child_exits

### R-NNGTQ: An unreadable host

While a session's host cannot be read (unattributed), nothing durable is recorded, not even a launch sentinel. An
unsettled session is listed as unknown. Stop, Restart, prompt delivery and guarded Delete refuse, including when the
host becomes unreadable between checking liveness and taking the kill root.

An unconditional Delete may end an unreadable terminal host under R-JTD92. A direct agent host with a foreign or
unreadable tag stays untouched. Every Delete refuses before teardown when it is a recorded host no runtime holds, or the
session's runtime found its tag foreign or cannot read it (a newer Farhelm's); the runtime's host is otherwise judged by
the runtime's status, and a foreign tag found only at Delete's last connection to it keeps the session for a retry
(R-FYA95).

A Delete requiring only that no tabs be open has permission to stop the agent. It can end an unreadable main terminal if
the supervisor still holds its runtime and the host process identity pinned at adoption. The supervisor must check the
pinned child (R-KQHJK) and confirm the adopted host ended.

A main placeholder can be unavailable even when its host now answers. For that same Delete, settle the socket (R-DMQQK).
It must be gone or answer with a tag naming the session. Count the host by its role and keep the checked connection
through shutdown (R-PEZB3). A pin retained after a failed retry alone cannot identify the current peer.

In both cases the supervisor must establish that no tabs are open. An unreadable tab or an unreadable recorded host
still refuses (R-JTD92).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_unreadable_host_records_nothing_and_its_verbs_refuse,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::no_tabs_delete_checks_the_host_at_a_main_placeholders_socket,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::an_ended_agent_guard_refuses_a_host_lost_before_taking_its_root,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_a_tab_that_becomes_unreadable_between_its_checks,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::guarded_delete_refuses_a_tab_lost_before_taking_its_root,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_ends_the_adopted_host_and_never_one_that_replaced_it

### R-ZF624: Sampling and the reap pass

The ticker samples a host's screen and title from the supervisor's emulator only once the runtime has caught up with the
host's journal. The shared liveness notifier wakes the ticker's reap pass, so a host agent's exit is recorded promptly.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_ticker_records_a_host_agents_exit_on_its_announcement,
review

### R-KQHJK: Kill roots for Stop, Restart and Delete

Stop, Restart and Delete take the root of their process sweep from the host's child as pinned at adoption (pid plus
start identity), re-checked against the process table, also when they find no live agent but that pinned child still
runs: the case of a host killed outright whose child ignored the hangup (`HostTerminal::leftover_child_root`).

A directly integrated agent's agent host is held to the same rule. Its runtime pins the host's child at every adoption,
reading the process between two `Info`s that both say it runs, before it reports itself connected; a child the host says
runs but that cannot be read is not adopted. Stop, Restart and Delete root their sweep at that pinned child, re-checked
against the process table, whether the agent runs or only that child outlived its host, without connecting to the host
the runtime holds (R-K6QFQ). A runtime reopened on its host after a Restart that did not complete or a failed Delete
keeps the closed runtime's pin until it adopts the host again, so a host that died meanwhile still leaves a root. The
recorded agent hosts no runtime holds have their children pinned the same way over a connection whose tag reads as this
session's: Delete's over the one its preflight verified, right after the check; Restart's, for the launches it settles
(every one but the runtime's, so with no runtime the current launch's too), over the one its tag was read on, kept while
the sweep runs and the host is shut down over afterwards; and a failed Restart's new host over the one it is then ended
over. A runtime that has never adopted its host (still connecting, or unable to read it) and carries no earlier pin
gives no root, and so does a host that stopped answering before its child was read.

Why: an agent host starts its child with no session marker, which the launch shim adds only later, and the agent or a
wrapper may scrub its environment or have it withheld; on a launch with no confirmed scope only a root reaches that
foreground tree (`CONTRACT/process-cleanup.md`, R-VWAAM, R-SB991).

enforced_by: test:crates/farhelm/tests/e2e/host_terminals.rs::stop_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/host_terminals.rs::restart_reaps_a_child_that_outlived_its_killed_host,
test:crates/farhelm/tests/e2e/host_terminals.rs::delete_guards_roots_and_ends_a_host_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_carried_pin_roots_a_runtime_whose_host_is_gone_until_the_identity_changes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_whose_running_child_cannot_be_pinned_is_not_adopted,
review

### R-EXVER: Stop leaves the host

A terminal host itself carries no session marker and sits outside the launch's scope. Stop therefore does not end the
host: it stays running and keeps showing the program's final screen.

enforced_by:
test:crates/farhelm/tests/e2e/host_terminals.rs::stop_kills_a_host_agents_tree_and_leaves_the_host_showing_its_screen

### R-2SM19: A launch that never started

A launch that never started is classified as such, and its error quotes the emulator's screen, only once the host's exit
record has been processed.

Why: the child can be reaped before its last output arrives; quoting the screen is sound because a host runs one child,
so the screen belongs to this launch.

A directly integrated agent's host has no screen: its error quotes the last lines the agent's stderr carried (R-8SQ2T).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_never_started_host_launch_quotes_the_emulators_screen,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_classifies_a_host_launch_from_its_exit_record

### R-VH7R6: A Stop that finds the child gone

A Stop that finds the child already gone waits up to two seconds for the host's exit record; if it does not arrive, Stop
records a plain exit, which the observer can still turn into the launch's error later. The launch shim's own failure
report (the sentinel) quotes no screen and is recorded at once.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_records_no_launch_failure,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_stop_before_the_exit_record_still_records_the_shims_report

### R-TN3Y6: Hook reports and the host's child

A hook report (the agent's per-launch conversation hook) is anchored at the host's child process. While the session's
entry is not yet published, the report is not refused: it waits for a later pass.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_host_agents_hook_anchor_is_its_child, review

### R-21907: Prompts wait for the catch-up

Prompt delivery checks whether bracketed paste is on from the emulator's modes, and only once the runtime has caught up
with its host's journal. Until then (after a supervisor restart, while the journal is still replaying), a prompt is
refused.

Why: before catch-up the modes the emulator holds are a past screen's.

A directly integrated agent has no emulator: its runtime refuses a prompt until it has adopted its host (R-D4659).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_to_a_host_agent_is_gated_on_its_paste_mode,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_waits_for_a_recovered_host_terminal_to_catch_up

### R-9FAC1: A prompt's paste and submit

A prompt is sent as one paste through an input sequence, then the submit through the same sequence once all of the paste
was written.

Accepted gap: input written between the two (an answer to a query the program asked meanwhile, a viewer's keys) lands in
the prompt.

Why: accepted rather than have the runtime hold its answers across two sends.

enforced_by: review

### R-CXYPQ: The hold wait's test

The orderly stop's pending-hold wait (R-PZH2F) decides whether a host terminal is held by comparing the "held" mark
(R-W3WFM) with the host child's pid. A directly integrated agent's agent host is not judged by a pid: its runtime holds
the host's only connection, so R-PZH2F counts any mark at its launch's path.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_hold_wait_waits_for_a_host_agents_child

### R-7GRHV: Only grid clients attach

An attach is refused, permanently (not as a retryable condition), with `InvalidRequest`, for a client that cannot show
grids. A client that can show grids gets a grid stream (R-M37BD). The attach names the stream it wants: a grid attach to
a directly integrated agent's session is refused, a direct-agent attach to a terminal is refused without detaching
whoever holds it, and a direct-agent attach is served by the agent's runtime (R-ZE9PQ).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_grid_client_attaches_a_host_agent_and_types_into_it,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::a_direct_agent_attach_to_a_terminal_session_is_refused_without_detaching_the_holder,
review
