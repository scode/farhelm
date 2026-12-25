# The supervisor's protocol server: internals

Rules for changing the server's connection handling, the TCP relay pumps and attachment uploads. Several of them protect
code that looks like multi-UI or multi-helm support and is not: a cleanup that removes it breaks reconnects and older
helms.

## Summary

**Connections**

- R-QRXHP: A supervisor sees many connections, all from its owner or from tools that are not helms; per-connection state
  stays per connection, and the reconnect-overlap guards stay (they are not multi-helm support).
- R-VRJGZ: The supervisor's lease sweep stays as it is (several helm connections, one lease per view, detaching a
  displaced window's leftovers); that is not multi-UI support.
- R-FCR49: Takeover admission serializes the ownership change with link registration and retires the old owner's links
  before routing upcalls to the new owner.

**TCP relay pumps**

- R-PG6P2: Demultiplexers never wait for a consumer.
- R-A7FSF: Supervisor relay admission, data and end share the bulk FIFO below interactive traffic; the helm's outgoing
  relay data shares the connection-wide upload enqueue allowance.
- R-JSYXV: Each relay future owns its accepted socket, route and pending admission cleanup; connection death or
  cancellation ends parked work.
- R-XETRS: Relays have no idle timer; task ownership and transport teardown cancel them, and shared-writer stall limits
  still apply to transport writes.

**Uploads**

- R-00NAE: An upload's receiving queue is bounded by bytes, one credit window, never by a number of frames.

## Rules

### R-QRXHP: Many connections, one owner

The connections are the helm's host connection, its previous one while a reconnect leaves the old one half-open, the
helm's provisioning and update probe, other full-authority tools, and session-authenticated peers such as an agent's
`farhelm` command. Per-connection state (channel ids, request ids, attachments, tunnel claims) stays per connection, and
the guards that keep a reconnecting helm's overlapping connections apart are correct and stay.

enforced_by: review

### R-VRJGZ: The lease sweep stays

The lease sweep serves several helm connections (older helms among them) and lets a view's agent terminal and tabs share
one lease. When a window that takes the seat opens a session whose terminals the displaced window has not closed yet,
the lease sweep is what detaches them. None of that counts as support for several UIs, so the single-UI rule does not
call for removing it.

enforced_by:
test:crates/farhelm-supervisor/src/service/terminals.rs::a_different_lease_displaces_every_terminal_of_that_session_alone,
test:crates/farhelm/tests/e2e/tab_lifecycle_edges.rs::a_second_lease_takes_over_both_terminals_of_one_session_only

### R-FCR49: Serialized takeover

The durable ownership change and registration in the upward link list happen under one serialization. What the previous
owner then sees is R-TNCXY's.

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover, review

### R-PG6P2: Demultiplexers never wait

enforced_by: review

### R-A7FSF: Relay traffic priority

enforced_by: review

### R-JSYXV: Relay tasks own their resources

enforced_by:
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::dropping_claims_closes_pending_sockets_and_releases_listeners,
review

### R-XETRS: No relay idle timer

Why: an idle WebSocket is healthy.

enforced_by: review

### R-00NAE: The upload queue counts bytes

A sender may fill its window with short frames (R-YQ1ZW sets no minimum), so many frames are not misbehavior. Data
beyond the window ends that upload alone, and the connection's reader never waits for the disk (R-PG6P2).

enforced_by:
test:crates/farhelm-supervisor/src/service/uploads.rs::short_pieces_within_the_window_never_overflow_the_queue,
test:crates/farhelm-supervisor/src/service/uploads.rs::data_beyond_the_window_ends_the_upload, review
