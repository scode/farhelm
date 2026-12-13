# The helm: how its parts fit

Rules for changing the helm crate as a whole: how its routes own accepted work, how long a handler may wait on a host,
how pushed state is invalidated, how supervisor errors cross into HTTP, and the test harness's one way in. A rule about
one child module (the UI channel, approvals, the agent requests, the store, the connection manager and the rest) lives
in that child's own spec files; `scripts/spec-for --map` lists them.

The serving shape, for orientation: the helm serves REST for CRUD (sessions, hosts), the UI channel's WebSocket
(`GET /api/ui`, which pushes live state) and one WebSocket per attached terminal, and answers every request against the
whole fleet. The connection manager owns one connection actor per registered host, the store holds the registry and the
last-known session cache, and the UI channel re-reads through the same handlers that serve REST, so there is one serving
path.

## Summary

**Owning accepted work**

- R-448M9: Ordinary HTTP handlers rely on the router's ownership boundary and do not spawn an additional whole-handler
  task.
- R-PPPBX: Operations with non-HTTP callers or a different contract keep owning their own work, task error mappings and
  lock boundaries; router ownership does not replace them (list in detail).

**Waiting on hosts**

- R-ZAP99: Bounding a handler's host wait is preferred over adding an accepted form.
- R-08Y9D: A helm route may change to its accepted form outright, keeping no second blocking mode for a client that does
  not exist.
- R-7H8GC: Each route converted to the accepted form names the state carrying its eventual outcome, reusing domain
  progress or one bounded operation-result collection keyed by envelope id.
- R-S5DV4: Routes are converted (to the bounded or accepted form) as the work that first ports them needs them, not in a
  sweep.

**Shared handlers and pushed state**

- R-VZZNA: When a shared `do_*` handler function changes behavior, check the supervisor relay path that also calls it.
- R-3FF5Q: Every mutation of a pushed collection bumps the fleet feed at its shared mutation boundary, including
  agent-relay writes and supervisor updates; the one exception is a seen write that only advances the mark time
  (R-WYVYZ).
- R-JDYE1: Changes to GUI reset and retry handling keep the helm's idempotency that the command line or agents use (for
  example the launch idempotency keys).

**Supervisor errors**

- R-CMWST: At its HTTP boundary the helm tracks who decided an error kind and maps supervisor-decided kinds through a
  per-arm justified table.
- R-8XAMB: The agent relay's `error_kind` and the terminal WebSocket were not audited against the cross-level error rule
  when it was written.

**Configuration and tests**

- R-G2ASX: The feedback URL is a parameter of the helm's state construction (tests use a stand-in server); there is no
  user flag, configuration key or environment variable for it.
- R-89PE4: End-to-end tests run the helm in their own process through `run_embedded` and use the credential it returns.

## Rules

### R-448M9: No whole-handler tasks

The router's boundary is R-97TAW.

enforced_by: review

### R-PPPBX: Narrower operations keep their own ownership

The narrower operations are template persistence and its notification, provisioning service operations, preference
consent cleanup, and hint invalidation. Their existing task error mappings and lock boundaries remain part of those
operations.

enforced_by: review

### R-ZAP99: Bound before accepting

The accepted form is reserved for the commands R-JC44E names, including background Podman probe refreshes
(`POST /api/hosts/{id}/podman-probe`, R-EKE6Y).

enforced_by: review

### R-08Y9D: No second blocking mode

The HTTP API's one client is the GUI (R-T9M0P), so no route keeps a blocking variant for another caller.

enforced_by: review

### R-7H8GC: A converted route names its outcome state

The outcome is success, partial result or refusal. Reuse existing domain progress where it exists; otherwise the outcome
goes in one bounded operation-result collection keyed by envelope id, with explicit completion and removal rules.

enforced_by: review

### R-S5DV4: Convert routes as work needs them

enforced_by: review

### R-VZZNA: Shared handlers serve the relay too

The command line and agents reach the same `do_*` functions through the supervisor relay (R-T9M0P).

enforced_by: review

### R-3FF5Q: Every pushed-collection mutation bumps the feed

The bump happens at the mutation's shared boundary, so the UI channel's projection runs whoever made the change: a REST
route, an agent-relay write or a supervisor update.

Exception: a seen write that only advances `seen_marked_at` changes a served row field without a bump (R-WYVYZ says
why). The next bump for any other reason serves it, and the UI channel re-diffs before each reply.

enforced_by: test:crates/farhelm-helm/src/feed.rs::registry_shape_changes_invalidate_and_no_op_reconciles_do_not,
test:crates/farhelm-helm/src/feed.rs::a_status_flip_on_a_host_bumps_the_revision,
test:crates/farhelm-helm/src/ui_channel_tests.rs::an_agents_approved_template_create_reaches_the_connected_ui, review

### R-JDYE1: GUI resets do not change agent or CLI idempotency

Beyond R-8BYNK (the GUI keeps no launch request keys or retry rules around a reset): idempotency the command line or
agents use stays, such as the launch idempotency keys the agent client sends (`crates/farhelm/src/agent_client.rs`).

enforced_by: review

### R-CMWST: Supervisor error kinds are translated case by case

This is R-R73TB (no error code is equivalent across levels by default) at the helm's HTTP boundary. `SupervisorError`
records whether the helm decided the kind itself or built it from a supervisor's `ControlMsg::Error` reply, and
`http_error` translates a supervisor-decided kind through `supervisor_reply_status`, where each arm says why its status
is right given that the supervisor is untrusted.

enforced_by: test:crates/farhelm-helm/src/lib.rs::http_error_maps_conflict_supervisor_error_to_409,
test:crates/farhelm-helm/src/lib.rs::error_kind_prefers_the_host_store_family_over_a_supervisor_error_in_the_same_chain,
review

### R-8XAMB: Unaudited error paths

The two were not audited against the cross-level error rule when it was written.

enforced_by: review

### R-G2ASX: The feedback URL is injected

The URL is a parameter of the helm's state construction rather than a constant, so Rust tests point it at a stand-in
server they start themselves.

enforced_by: test:crates/farhelm-helm/src/feedback.rs::production_sends_to_the_project_endpoint, review

### R-89PE4: Tests use the embedded helm's credential

They have no other way to authenticate (R-D7KA1).

enforced_by: review
