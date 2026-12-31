+++
summary = "The supervisor's protocol server: connections and the one owning helm, writer queues and flow control, the agent relay (upcalls, error classes, mutation fence; contract in crates/SHARED/agent-relay.md), change hints, the whole session list, file downloads, managed credential files, attachment uploads, TCP relays and tunnel listeners."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/terminal-host"]
wire_depends = ["crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/client"]
exports = ["crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep"]
implements = ["hosts-connection","security","agent-cli-core","agent-cli-approvals","attachments","file-links","open-url-and-tunnels","terminal-core","destructive-consent","host-operation-waits","sessions-delete","sessions-restart","session-list","durability-and-upgrades","environments-credentials","environments-sandbox-sessions","environments-containers","direct-agents","sessions-lifecycle","process-cleanup","session-creation","agent-cli-environments","terminal-tabs"]
implements_rules = ["R-RSKP3","R-ZKTPS","R-20VZQ","R-NDD3T","R-39HEM","R-C7QWK","R-0BN45","R-2AB7P","R-64YSH","R-H041Z","R-4MQ7F","R-YA7TT","R-T1YQK","R-4WQD3","R-5SAXR","R-V7A8S","R-9D6XX","R-457RG","R-M7QSN","R-YVWZJ","R-48MNQ","R-4KYS3","R-QWGG7","R-P951M"]
mixed = ["crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/grid_stream"]

[[owns]]
path = "crates/farhelm-supervisor/src/attachments.rs"
tag = "move"
reason = "per-session attachment directory and naming behind uploads.rs; to src/service/ (re-exported for the CLI, which uses attachments::session_dir)"

[[owns]]
path = "crates/farhelm-supervisor/src/service/agent_relay.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/channels.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/connection.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/credential_files.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/downloads.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/handlers.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/hints.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/listing.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/mod.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/request_modes.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/tcp_relays.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/terminals.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[owns]]
path = "crates/farhelm-supervisor/src/service/uploads.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src/service"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the protocol server's consumer surface (ownership, hints, the session list, file reads, managed credential files, attachments, TCP relays and tunnels) is about 32 wire rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "32 rule summaries come to 5.5 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The supervisor's protocol server

What the helm and other peers of a supervisor may rely on over its socket: who owns the supervisor, change hints, the
session list, file reads, managed credential files, attachment uploads, and TCP relays and tunnel listeners. The agent
relay's contract is in `crates/SHARED/agent-relay.md`; the helm-side meaning of these messages is in the product parts
this module implements.

## Summary

**Hello and ownership**

- R-3SF5E: The supervisor reads the peer's hello before replying, and still sends its actual protocol and build on a
  version mismatch.
- R-TNCXY: A supervisor that refuses a different helm returns `helm_owner_refusal` with the owner's tag, whether it is
  connected, its last accepted host hello's time and an opaque ownership revision. When it refuses for the protocol
  version, it does so only where it can tell (see detail), so a missing field there proves nothing.
- R-0FP2B: The supervisor database (since schema 36) holds the owner record, left empty on upgrade; provisioning probes
  never populate it.
- R-J9RA4: A known host's helm includes the recorded host identity in its hello; a takeover hello must match both that
  identity and the owner revision the user approved.
- R-Q8FVZ: The supervisor assigns a new owner revision on every ownership change, so one approval cannot be spent on a
  later owner.
- R-R9QBW: The supervisor keeps its non-displacing attach only so older helms keep working; the current helm never uses
  it.

**Change hints**

- R-R609P: `SessionsChanged` is a content-free hint; the helm still learns what changed by listing, and the hint only
  moves that listing earlier.
- R-MQYER: The supervisor owes a hint when a listed value changes. Serving a listing never earns a hint.
- R-ZD6E6: Hints are coalesced to at most one per 200 ms and sent on every admitted host connection's writer queue
  without waiting for room (a connection that owes one is tried at most once per two seconds, R-B18YY).
- R-B18YY: A hint that meets a full queue is owed, not dropped, and retried every two seconds for that connection until
  queued; while it owes one, the connection gets at most one attempt per two seconds, fresh changes included, and one
  slow connection never holds back another. Terminal output can keep it owed until the helm's 30-second poll (accepted
  gap).
- R-FGV3A: Listing replies never run a capture sweep or commit outcomes; a terminal exit hints before observation and an
  outcome change hints again.

**The session list**

- R-0XJD7: The session list is served whole: `ListSessions` carries only a request id, and `SessionList` is cut at
  `LIST_SESSIONS_CAP` with `truncated` set when the cut applied.
- R-F0JX5: The session-list wire has no cursor, page size or order contract; the helm sorts every host's rows itself.
- R-17MFR: A session-list reply too large for a frame is refused at the writer's size backstop, so the host reports a
  failed listing, not a short one.

**File reads**

- R-FVFVW: File stat and download messages on the supervisor wire are helm-only.
- R-VRBXS: File paths resolve on the supervisor against the session's recorded working directory and the account home
  captured at daemon startup.
- R-TN67E: Stat opens the file to prove readability, follows symlinks and reports the resolved absolute path, size and a
  typed refusal; a download's begin opens and checks the file again independently.
- R-BRQB7: Only regular files up to 100,000,000 bytes are readable; the cap is enforced per chunk, so growth past it
  fails the whole transfer.

**Managed credential files**

- R-4FXJF: `SyncCredentialFile` is full-authority and declared-helm only, serialized off the reader behind a monotonic
  delivering-connection fence (`CredentialFileReplaced`) and per-slot nonzero order (`CredentialFileBehind`), writing or
  removing only its slot atomically (0600) and clearing that slot's leftover staged copies, keeping authority and
  content-validation refusals fixed while reporting OS I/O errors on write/remove failures, and never logging or echoing
  content (detail).

**Attachments**

- R-AR0S4: Attachments land in `~/.local/state/farhelm/attachments/<session-id>/` and are deleted with the session.
- R-61HN9: Attachments have no size cap in v1; every hop streams under a credit window, so a large file costs time, not
  memory.
- R-69QAJ: A write or fsync failure reported before publication publishes nothing and shows a visible error, never a
  truncated file at the published path. `UploadAborted` is sent only for an upload that published nothing and no longer
  can; an unconfirmed publication gets only an `Error`.
- R-YWXPG: Publication fsyncs the staging file and hard-links it to the first free candidate name without clobbering
  another attachment.

**TCP relays and tunnels**

- R-TC4QA: Raw TCP relay channels are helm-only; `BeginTcpRelay` fixes a nonzero channel's bidirectional byte meaning
  (message roles in detail).
- R-VG85N: Session-authenticated peers cannot open, acknowledge or close TCP relay channels.
- R-QRNR9: Before dialing, the supervisor refuses missing and retired containerized sessions and confines the target to
  loopback without DNS.
- R-1WFYD: Relays use the attachment chunk cap and byte window both ways, acknowledging cumulatively only after the
  target socket accepts the bytes.
- R-ZMAJE: Relay TCP reads, short ones included, are forwarded immediately, never held to fill a frame.
- R-X1Z12: `TcpRelayEof` half-closes only its sender's direction after the data before it; both ends finishing completes
  the relay, and a failure cancels both pumps and is never overwritten by success.
- R-4B8XT: Channel ids stay reserved after ending or cancellation; a relay cannot inherit an earlier terminal, upload or
  download channel.
- R-W6A8Z: A full-authority connection claims tunnel ports once (a failed claim may be retried), at most 32 distinct
  nonzero ports other than 22, and the supervisor binds every IPv4 loopback listener or none.
- R-BWV30: Tunnel listeners, pending accepted sockets and active relays belong to the claiming connection, with no
  release or takeover, and are withdrawn before its unrelated teardown waits.

## Rules

### R-3SF5E: Hello order and version skew

The actual protocol and build serve the other peer's version-skew and Update workflow.

enforced_by: review

### R-TNCXY: The owner refusal

Beyond R-FS03P (the supervisor refuses a different helm and reports who owns it and when that helm last connected): the
refusal rides in the hello as `helm_owner_refusal`, with the connected flag and the ownership revision. The host
identity and schema remain in the hello. After a takeover, the previous owner sees the refusal on its next dial.

On a protocol difference the supervisor only reads the owner record: it claims nothing and accepts no takeover. It
leaves the field out when the helm's identity is missing or fails the hello's checks (R-GC02T), when the hello expects
another host identity, or when the owner can't be read. Its hello goes out in every case (R-3SF5E).

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover,
test:crates/farhelm-supervisor/src/service/connection.rs::supervisor_hello_reports_the_owners_identity_to_a_claimless_reader,
test:crates/farhelm-supervisor/src/service/connection.rs::a_helm_on_another_protocol_is_told_the_owner_and_changes_nothing

### R-0FP2B: The owner record

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover, review

### R-J9RA4: Hellos carry the recorded identity

Why: so an endpoint that has since changed cannot be claimed or taken over by mistake.

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover,
test:crates/farhelm-helm/src/manager.rs::a_retry_after_failed_setup_sends_the_newly_recorded_identity, review

### R-Q8FVZ: A new revision per ownership change

A retry after a lost reply cannot spend the user's approval on a later owner.

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover, review

### R-R9QBW: The non-displacing attach

The non-displacing attach is the protocol's `ControlMsg::Attach::if_unowned`.

enforced_by: review

### R-R609P: A hint carries no content

`ControlMsg::SessionsChanged` is a message in the upward direction: a content-free hint that something a user can see
about the host's sessions changed.

enforced_by: test:crates/farhelm/tests/e2e/change_hints.rs::supervisor_side_changes_reach_the_helm_without_its_poll

### R-MQYER: When a hint is owed

A hint is owed for a terminal exiting, an unavailable terminal being adopted again (one whose program has already ended
leaves the hint to that exit) or found ended, a status transition, the activity and work-start stamps advancing, a
restart offer changing, and every lifecycle mutation. A change to the listed `unsaved_conversation` (R-09ZDC) also owes
a hint, even when the status and restart offer stay the same.

Why: so hints and the refreshes they cause cannot feed each other.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_opening_hints_when_the_previous_conversation_becomes_visible,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_shell_job_changes_no_row_and_earns_no_hint,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_readoption_hints_only_when_the_terminal_returns_or_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::adopting_an_agent_that_already_ended_leaves_the_hint_to_its_exit,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::readoption_keeps_agent_process_pins_when_its_socket_disappears,
test:crates/farhelm-supervisor/src/service/capture.rs::an_advance_that_changes_the_restart_offer_hints_at_once,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_liveness_wake_commits_an_exit_and_hints,
test:crates/farhelm-supervisor/src/service/ticker.rs::publishing_held_activity_moves_the_stamp_at_once_and_hints, review

### R-ZD6E6: Coalescing and sending hints

enforced_by:
test:crates/farhelm-supervisor/src/service/hints.rs::marks_coalesce_into_one_hint_per_gap_and_keep_the_trailing_edge,
review

### R-B18YY: A full queue owes the hint

A connection that owes a hint holds a single flag, however many changes follow, and the sender tries again two seconds
later on its own timer until one is queued. While a connection owes a hint it gets at most one attempt per two seconds,
fresh changes included, so a queue that keeps filling and draining (a busy terminal over a slow link) costs the helm at
most one refresh per two seconds rather than one per 200 ms. A healthy connection keeps the 200 ms pace, and one slow
connection never holds back another.

Accepted gap: an attempt only takes a free slot and never waits in line, while terminal output and replies wait for room
and are handed each slot that frees. While a busy terminal keeps a slow link's queue full, every attempt can find it
full, and the hint stays owed until the helm's 30-second backstop poll (R-9HWHF) reads the list anyway. That host's
session list, the other sessions' statuses, exits and waiting states included, can then lag by up to about 30 seconds,
and a waiting alert by as much. Nothing is lost: the poll's listing waits its turn and arrives.

enforced_by:
test:crates/farhelm-supervisor/src/service/hints.rs::a_full_writer_queue_owes_the_hint_and_gets_it_at_the_retry,
test:crates/farhelm-supervisor/src/service/hints.rs::an_owing_connection_is_tried_once_per_retry_period_whatever_is_marked

### R-FGV3A: Replies only read

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::a_wake_caches_uncommitted_launch_errors_without_sweeping_reports,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_liveness_wake_commits_an_exit_and_hints, review

### R-0XJD7: The whole list

`LIST_SESSIONS_CAP` is a few hundred rows, one constant in farhelm-proto that every layer reads.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::list_sessions_honors_the_session_cap_at_the_handler_level,
test:crates/farhelm-supervisor/src/service/listing.rs::the_cap_keeps_the_newest_rows_and_flags_only_a_real_cut

### R-F0JX5: No paging or order contract

The helm sorts in memory, for whichever order a client asks, so the sequence a supervisor chooses is not part of the
protocol.

enforced_by: review

### R-17MFR: An oversized listing is an error

A host with a single record too large to ship reports a failed listing rather than a silently shortened one.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::list_sessions_call_site_refuses_a_record_too_large_to_fit_alone,
test:crates/farhelm-supervisor/src/service/connection.rs::reply_frame_substitutes_error_for_oversized_reply

### R-FVFVW: Helm-only file reads

Beyond R-MCW64 (only the helm can ask the supervisor for file reads): the messages are `StatFile`/`FileStat` and
`BeginDownload`/`DownloadStarted`, with `DownloadAck`, `AbortDownload` and `DownloadEnded` for the streamed read.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create,
review

### R-VRBXS: Where file paths resolve

enforced_by: test:crates/farhelm-supervisor/src/service/downloads.rs::paths_use_session_cwd_and_captured_home

### R-TN67E: Stat and begin each check

A hover reserves nothing.

enforced_by:
test:crates/farhelm-supervisor/src/service/downloads.rs::stat_checks_kind_readability_size_and_symlink_target,
test:crates/farhelm/tests/e2e/file_downloads.rs::stat_and_credit_paced_download_use_the_session_host

### R-BRQB7: The download size cap

Beyond R-XRKHP (readable regular files no larger than 100 MB, including while transferring): the cap is exactly
100,000,000 bytes, and reads run to EOF with the cap enforced before each chunk is forwarded.

enforced_by: test:crates/farhelm-supervisor/src/service/downloads.rs::credit_paces_read_and_growth_past_limit_fails,
test:crates/farhelm/tests/e2e/file_downloads.rs::oversized_file_refusals_preserve_the_shared_connection

### R-4FXJF: Writing managed credential files

The request names a slot, never a path (R-YRX91), and the handler writes only `<state_dir>/agent-credentials` or
`<state_dir>/github-token`, never a vendor's configuration. A session-authenticated peer is refused `Unauthorized`.

The request is handled off the connection's reader, so its fsyncs do not hold it (R-S6GA7). Requests are applied one at
a time across every connection, since a helm's reconnect can briefly leave two connections delivering at once. A handler
cancelled when its connection closes loses only its reply: the write it started finishes, and none is left half done.

The helm can give up on a delivery (its reply bound expires, or the connection's lease ends) while the supervisor still
holds it, and then send a newer one for the same slot, on the same connection or on a new one. The abandoned request can
be still unread on a stalled old connection, or already read and waiting for the lock (which wakes its waiters in no
particular order), when the newer one is applied. Neither the order in which the readers read requests nor the order in
which their tasks run says which is newer, and if the abandoned request were applied last it would leave old content on
disk (a credential the user withdrew, which launches would then use) while the helm records the newer one as delivered.
Two rules decide instead.

First, a fence on use. Each admission of a connection that declares itself the helm's host connection (it answers agent
requests), a same-owner reconnect and a take-over alike, takes the next number of a supervisor-wide count, under the
same lock that admission holds, and the number belongs to that connection. The fence is the greatest number of any
connection that has sent a request: the connection's reader raises it as it reads the request, before the file work is
spawned, so it follows the order requests were read in, not the order the lock wakes its waiters in. Under the
credential file lock, before anything else, the file work compares the request's number with the fence: a request
numbered below it is answered `CredentialFileReplaced` and writes nothing, whether it was read before the newer
connection was admitted or after, and whether or not it was already waiting for the lock. A connection that never
declared itself (a tool's, or a test client's) has no number and is refused `Unauthorized` with fixed text; the helm
sends these requests only on its host connection.

This covers every way a stale request can arise: after a reconnect, a restart of the helm (whose old connection is not
retired, the owner being the same), a host removed and added again, or a take-over, the next delivery goes out on a
connection admitted after the one holding the stale request, and its first request fences that one out. A stale request
whose file work began before that first request was read lands and is then overwritten by it: the helm made the slot's
stamp unknown before sending the stale request, and before taking over, a new owner makes both slots unknown in its
delivery record (R-VFXDK), and sends no take-over if that fails, so the new connection's pass sends the slot again,
resending above the slot's order if it is answered Behind. On the local host, which gets no delivery pass, the helm
instead records before the take-over that cleanup is due, and sends removals of both files at each connection until both
are confirmed (R-QXX9C, R-VFXDK). The removals are best effort.

The fence moves on use, never on admission alone. A connection that is admitted and never delivers fences nothing: a
duplicate host entry's connection, which the helm drops right after its hello, an attempt the helm abandoned whose hello
was read late, or one whose hello reply could not be written. Fenced on admission, any of them would lock out the
connection the helm actually delivers on. And the fence never moves back when the connection that raised it ends. Were
it to fall back to an older live connection, a stale request still queued there could land after the newer connection's
delivery: a helm restarted with its clock behind sends on its new connection, which then dies while an older half-open
connection still holds a higher-ordered request. So a helm that hands deliveries back to an older connection after a
newer one delivered and ended is answered Replaced there, and reports that delivery as failed (R-0FYHC in the helm's
credentials internals). The count and the fence are kept in memory only, which is enough: a connection dies with the
supervisor process that admitted it, so no older connection survives a restart, and within one process admission order
is the helm's connection order.

Past the fence, each request carries the helm's order for its host and slot (R-YRX91), and a request is tried only when
that order is greater than the last order tried on its slot; any other is answered `CredentialFileBehind` with the
slot's order as `tried`, without touching the file. Order 0 is refused with fixed text. The slot's order moves to a
request's as soon as its file operation is attempted, whether or not it succeeds: a write can fail after its rename, or
a removal at the directory fsync, and so take effect anyway, and an older request must not land over it. A retry from
the same helm carries a higher order anyway. A slot's order outlives the connection that set it, so a new owner whose
orders start below the slot's (another helm taking the supervisor over, or a restarted helm whose clock stepped back) is
answered Behind with the order to resume above (R-0FYHC in the helm's credentials internals). The two slots are ordered
independently. The slots' orders are kept in memory only, for the same reason as the fence.

Content the supervisor's own reader of that file would refuse is refused, not installed, because installing it would
turn a delivery the helm saw succeed into launches that fail later. A removal fsyncs the directory, so a crash cannot
bring back a credential the helm has recorded as withdrawn. Once a request passes the fence and the order check, its
file operation starts by removing the slot's own staged copies (`.<name>.tmp-<uuid>`) that an interrupted write left.
The directory fsync covers them. A copy that cannot be removed fails the request, whose order counts as tried. A request
answered Replaced or Behind removes nothing. Authority, order-zero, and content-validation refusals are fixed text so
credential content is never echoed; file write/remove I/O failures may include the OS I/O error (error kind / errno,
never content) in both the log and the Error reply (R-4Z3DG).

enforced_by:
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_delivery_installs_and_replaces_the_exact_private_file,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_removal_unlinks_only_its_slot_and_tolerates_absence,
test:crates/farhelm-supervisor/src/service/credential_files.rs::removing_an_absent_file_still_syncs_the_directory,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_removes_its_slots_staged_copies,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_that_is_not_tried_leaves_staged_copies,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_staged_copy_that_cannot_be_removed_fails_the_request,
test:crates/farhelm-supervisor/src/service/credential_files.rs::refused_content_leaves_the_installed_file_and_is_never_echoed,
test:crates/farhelm-supervisor/src/service/credential_files.rs::failed_file_operations_report_the_os_error_without_the_token,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_ordered_before_an_applied_one_is_behind_and_leaves_the_file,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_queued_request_from_an_old_connection_is_refused_after_a_reconnect,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_queued_request_from_the_previous_owner_is_refused_after_a_take_over,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_read_on_a_replaced_connection_is_refused,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_on_an_undeclared_connection_is_refused,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_connection_admitted_later_that_never_sends_fences_nothing,
test:crates/farhelm-supervisor/src/service/credential_files.rs::the_fence_stays_when_the_connection_that_set_it_closes,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_newer_connections_request_answered_behind_still_fences_older_ones,
test:crates/farhelm-supervisor/src/service/credential_files.rs::order_zero_is_refused_with_fixed_text,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_failed_write_still_advances_the_slots_order,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_session_authenticated_peer_is_refused,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_delivery_waiting_for_the_lock_does_not_hold_up_the_connections_reader,
test:crates/farhelm-supervisor/src/service/handlers.rs::declared_nonblocking_requests_process_the_following_frame_under_contention

### R-AR0S4: Where attachments land

Beyond R-3N6VC (a per-session directory under the supervisor's data area, never the working directory): the directory is
`~/.local/state/farhelm/attachments/<session-id>/` under the default state directory.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::an_upload_lands_in_the_sessions_attachments_directory_at_the_reported_path,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::deleting_a_session_removes_its_attachments_directory

### R-61HN9: No attachment size cap

Beyond R-80P3Q (expected use, not a required numeric size limit): there is no cap in v1, and every hop streams the bytes
under a credit window.

Why: the bytes are the user's, on the user's own machine.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::acks_are_cumulative_and_never_precede_the_write_they_claim, review

### R-69QAJ: Failures publish nothing

Beyond R-8QVF2 (partial files never become published attachments): a write or fsync failure reported before publication
produces a visible error.

The helm reports an upload as definitely not stored on the strength of `UploadAborted` (R-YFS7C), so changing when it is
sent is a change to relied-on behavior (R-BHMV9). When the publication itself fails, `UploadAborted` goes out before the
commit's `Error`.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_storage_failure_mid_stream_aborts_the_transfer_and_publishes_nothing,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_commit_time_filesystem_fault_is_a_correlated_error_with_no_debris,
test:crates/farhelm/tests/e2e/attachment_uploads.rs::a_publication_that_outlives_its_bound_frees_the_session

### R-YWXPG: Publication without clobbering

Final publication runs on a blocking thread.

enforced_by:
test:crates/farhelm/tests/e2e/attachment_uploads.rs::two_uploads_of_one_name_both_publish_under_distinct_paths,
test:crates/farhelm-supervisor/src/attachments.rs::collision_candidates_suffix_the_stem_then_fall_back_to_generated_names

### R-TC4QA: TCP relay channels

The channels carry the Mac app's localhost tunnels. `TcpRelayStarted` correlates admission, while `TcpRelayAck`,
`CloseTcpRelay` and `TcpRelayEnded` belong to the channel.

enforced_by: test:crates/farhelm-proto/src/lib.rs::tcp_relay_wire_preserves_literal_and_request_reply_classification,
review

### R-VG85N: Session peers cannot relay

The restricted operation allowlist does not admit them.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create,
review

### R-QRNR9: What a relay may dial

Beyond R-RNSFG (IPv4 then IPv6 loopback for named localhost and wildcard targets): the supervisor refuses missing
sessions and retired containerized sessions before dialing, confines the target to literal loopback otherwise, and does
no DNS lookup.

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::supervisor_refuses_non_loopback_zero_port_and_missing_session,
test:crates/farhelm/tests/e2e/tcp_relays.rs::websocket_round_trip_uses_ipv6_loopback_fallback,
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_tcp_relays

### R-1WFYD: Relay flow control

The wire's chunk cap, window and acks are R-YQ1ZW and R-HPH6N; this is the supervisor's side of them.

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::bidirectional_tcp_bytes_cross_more_than_one_credit_window,
review

### R-ZMAJE: Short reads go out at once

The supervisor's side of R-YX8B6. A shared bounded byte inbox coalesces arbitrary packet boundaries without the
file-download queue's full-frame assumption.

Why: waiting to fill a file-sized frame would deadlock a short HTTP request whose client is waiting for a response.

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::short_http_request_receives_response_without_half_closing

### R-X1Z12: Half-close and completion

The receiver drains the bytes that preceded `TcpRelayEof` in the same FIFO and shuts down its socket's write half while
the opposite pump continues.

enforced_by:
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::reader_accepted_relays_exceed_the_window_with_both_half_close_orders,
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::shared_bridge_preserves_response_after_request_half_close

### R-4B8XT: Channel ids are never reused

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::cancelled_tcp_channel_cannot_become_a_file_or_terminal_stream,
test:crates/farhelm-supervisor/src/service/channels.rs::a_refused_relay_channel_cannot_be_reused_by_any_stream

### R-W6A8Z: Claiming tunnel ports

The same relay pump carries supervisor-accepted connections. The claim message is `ClaimTcpTunnelPorts`; a failed claim
can be retried.

enforced_by:
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::claims_are_validated_all_or_nothing_and_retry_only_after_failure

### R-BWV30: Tunnels belong to their connection

Beyond R-V1HRE (listeners belong to the claiming connection and close when it ends): nothing releases a claim early or
lets another connection take it over, and the claim's listeners, pending sockets and relays are withdrawn before the
connection's unrelated teardown waits.

enforced_by:
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::other_connections_cannot_take_over_or_consume_pending_sockets,
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::reader_teardown_closes_tunnels_before_waiting_for_a_held_handler
