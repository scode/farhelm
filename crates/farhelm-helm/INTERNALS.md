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
  task, except to let work outlast a reply sent at the host reply bound (R-JEEEJ).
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
- R-DRTZS: A configuration import takes host removal's locks for every host plus the tunnel gate, automatic-update
  admission, place-claim publication and recipe admission, in the detail's one fixed order; refuses busy work instead of
  waiting, and reconciles the running helm (teardown, tunnels, registry sync) after its commit. Work that began before
  that commit and registers after it is refused: a recipe build, Rebuild or preparation, a recipe Delete, an environment
  launch (an agent's counts only once it starts, after its Allow), and a new host's Add sandbox offer whose Continue
  began before it, whether answered or skipped (R-E9DEE).

## Rules

### R-448M9: Work that outlasts the router's task

The router's task (R-97TAW) ends with the reply. A route that answers at the host reply bound while its work goes on
runs that work on one task of its own.

enforced_by: review

### R-PPPBX: Narrower operations keep their own ownership

The narrower operations are the template saves and deletes that agent requests share with the HTTP routes (including
their notification), provisioning service operations, preference consent cleanup, and hint invalidation. Their existing
task error mappings and lock boundaries remain part of those operations.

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
`refusal` translates a supervisor-decided kind through `supervisor_reply_status` for both HTTP errors and a save's
streamed error (R-ESSR9). Each arm says why its status is right given that the supervisor is untrusted.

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

### R-DRTZS: Configuration import's locks and reconciliation

Imports run one at a time, a second refused as another import, and the route is owned so a disconnect never splits an
import's commit from its reconciliation. An import replaces every ordinary SSH host at once, so it takes the locks host
removal (`ProvisioningService::delete_registered_host`) takes for one, for all hosts, each per-host kind in ascending
host ID order, in this order: every registered host's provisioning lock without waiting (a held one refuses the import
with the busy host named, as removal never waits, R-09A25; the rows are then re-read, and a host added or removed
meanwhile refuses it; either early refusal also names every blocker an inspection would), the removed hosts' Tailscale
destination locks, the tunnel mutation gate, the automatic-update admission lock, every host's cache-write lock, the
place-claim publication lock, and the recipe-build admission (closed for the import's duration). The gate precedes the
cache-write locks because a session Delete forgets its cache rows under the gate. Recipe work, a host being added, and
provisioning runs found in flight under those locks become blockers. A recipe build, Rebuild or preparation that is
still reading its recipe, API key or SSH access is not registered yet, so it is no blocker: if the import commits before
it registers, it is refused as if the import were still running, since what it read may have been replaced or revoked.
The same goes for an environment launch that began before the commit and registers its environment after it, since it
reads its custom agent and recipe in between; for a recipe Delete that was requested before the commit and had not yet
closed the recipe's admission, which would otherwise delete an imported recipe of the same name; and for a new host's
Add sandbox offer whose probe began before the commit, however much later it is answered or skipped. An agent's
environment launch is checked only once it starts, after its Allow and the checks that follow it. It keeps the command
its approval card showed (R-6CE4M) and reads the recipe again, held to the scope on the card (R-XRQAT), so an import
that commits while the card is open does not by itself refuse it. A setup rerun needs no check, since its environment
host blocks every import (R-CC2S1). An import that ends refused refuses only work that asked to start or register while
it held recipe admission.

After the store commits, under those locks: each removed SSH host is torn down with host removal's teardown (actor
stopped by ID, delivery and wake state forgotten; R-74XK6, R-GNCXH), and automatic sign-ins are cancelled when automatic
updates are now off. Stopping a removed host's actor retires its outbound tunnels with its supervisor connection
(R-6D95X). Release automatic-update admission before closing the desktop's localhost tunnels. Close all of those under
the gate because tunnel consent was reset (R-Z0J91), and clear failed recipe place checks (R-88QNM). The removed hosts'
Tailscale routes are then retired with only the provisioning locks and the removed hosts' destination locks still held,
since that waits on their ssh masters to exit. Once every lock is released, the registry is synced so imported hosts get
actors (R-VW8VG), and the fleet feed is bumped. A sync that fails after the commit answers 500 saying the configuration
was imported and that restarting Farhelm connects the imported hosts.

enforced_by: test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_is_refused_while_a_host_is_being_set_up,
test:crates/farhelm-helm/src/config_routes_tests.rs::a_second_import_is_refused_as_another_import,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_and_a_session_delete_never_wait_on_each_other,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_replaces_the_hosts_the_running_helm_connects_to,
test:crates/farhelm-helm/src/config_routes_tests.rs::an_import_finishes_after_its_caller_leaves,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_configuration_import_closes_recipe_admission_until_it_ends,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_import_committed_while_a_build_reads_its_inputs_refuses_the_build,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::an_import_committed_while_a_preparation_reads_its_inputs_refuses_it,
test:crates/farhelm-helm/src/environment/podman/tests.rs::an_import_committed_before_place_work_is_admitted_refuses_it,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::an_import_committed_while_a_launch_reads_its_recipe_refuses_the_launch,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::an_import_committed_while_a_launch_reads_its_custom_agent_refuses_the_launch,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::an_import_committed_while_a_delete_is_checked_refuses_the_delete,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_import_committed_while_an_add_is_offered_refuses_the_answer,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_import_committed_while_an_add_is_probed_refuses_the_skipped_answer,
review
