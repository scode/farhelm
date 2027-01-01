# The helm's session routes: internals

Rules for changing how the session routes resolve their target, record what a mutation did, compose Replace, carry the
one-time initial prompt, open saved files, clean up staged downloads and keep tunnel listeners.

## Summary

**Routing and recording**

- R-9J13N: Session operations resolve the full reference's entry and check membership from cache columns, never the
  stored metadata.
- R-0CJ9V: The live detail path reads the owner's whole list, the only list the wire serves.
- R-B6P9Y: Each recording write carries its routing claim (a never-reused connection token plus the identity) and is
  dropped if the connection changed since.
- R-CP674: Mutation writes are serialized against the host's refresh; a refresh whose drain predates one declines to
  commit.

**Replace and create plumbing**

- R-QT4W7: Replace reads the source live, uses `mode_from_source` for copies and one `(claim, client)` for create and
  delete. For a direct Error whose agent is not shown ended, the live read must confirm the displayed failed run before
  creation, including on a YOLO answer. The same guard goes to the source Delete. If the request names the launch that a
  YOLO question showed, the live read must match it before creation. An agent's Replace checks every copied launch
  against the live row before creation. It also checks the rest of its guard, and that no agent command is in flight on
  the source, before creation. It has no displayed failed run, and its card covers stopping whatever runs when
  `--stop-if-running` was given.
- R-JA8WQ: Replace accepts the supervisor's `NotFound` on source removal (on every host, R-WBB7X) and, in a
  session-owned environment, reports `Sealed` on create as “being deleted”.
- R-D3VHJ: UI and agent deletes share the helm's approval denial, teardown and best-effort local cleanup; Replace shares
  the successful local cleanup after inheriting its pin.
- R-2MM5W: The initial prompt travels beside the reusable launch through `CreateExtras` and `CreateSession` to the
  supervisor's `CreateInputs`.

**Byte paths**

- R-93WEZ: The helm reads the open list for each stat hint and again at open time; the opener sees only the new local
  save.
- R-BC6W2: Download staging leftovers from earlier builds, crashes and force-quits are not reclaimed (accepted gap).

**Tunnel listeners**

- R-71PG1: The helm owns tunnel listeners by session, canonical target and remote port, on IPv4 loopback at a
  kernel-chosen port, never the remote port number, with `SO_REUSEADDR` off.
- R-8K2DW: Tunnel listeners live in helm memory through agent stop or restart and host disconnect; each accepted socket
  re-resolves the session route and must match the original host and any known installation identity.
- R-N6T5H: The tunnel mutation gate orders listener creation, consent persistence and deletion cleanup; it never covers
  relay traffic or the native opener.

## Rules

### R-9J13N: Routing reads cache columns

The route parses the full reference, resolves its entry UUID and checks only that entry's membership. A row whose
payload no longer decodes still routes, so a live session is never made unreachable by a corrupt copy of its own
details.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::full_references_route_same_suffix_only_on_the_selected_entry, review

### R-0CJ9V: Live detail reads the whole list

There is no single-session wire read.

enforced_by: review

### R-B6P9Y: Recording writes are claim-bound

A delayed reply then cannot file one install's session under another's name.

enforced_by: review

### R-CP674: Refreshes cannot erase mutation records

A refresh that would erase a mutation's record declines to commit rather than erasing it.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_refresh_that_predates_a_create_cannot_erase_it

### R-QT4W7: Replace is a composition

`POST /api/sessions/{id}/replace` composes the ordinary create and delete; it is not a third code path. It routes the
source by owner lookup like any other lifecycle operation. It reads the source's row live from the owning host, the same
live read the agent Clone path (`clone_for_agent`) performs, and never from the cache, because the cache serves the
stale list and is never a source for a fresh mutation. It copies the row's stored launch through
`sessions::mode_from_source` (shared with `clone_for_agent`), which refuses a legacy session. It then calls
`do_create_session` and a delete, reusing the one `(claim, client)` pair the owner lookup produced for both calls rather
than re-routing before the delete.

For a direct Error whose listing does not show its agent ended, the helm checks the target before creation, including on
a YOLO answer. If the live read cannot confirm the displayed failed run, the helm refuses the request without creating
anything. A matching identity says nothing about which processes are alive. A direct Error shown ended carries the
ordinary ended-agent guard: a single Replace in the app checks it only at the source Delete (R-2PHC8), while a bulk
Replace also compares it against the live row before creating (R-T6SEX).

The answers to Replace's YOLO question that approve the copied launch send that launch as `expected_launch` (R-WCVME).
If the live source's launch differs, the helm refuses with `Conflict` and creates nothing. A plain Replace in the app
that no question preceded copies whatever the live read finds. An agent's Replace that copies the launch always checks
that it still matches the live row (R-43TD4).

The run can still change during creation. The same guard goes to the source Delete (R-399SH), where the supervisor
checks the run again and enforces any liveness conditions. If it refuses teardown, the replacement already exists and
the helm reports both sessions (R-SBZ3E, R-2PHC8, R-WBB7X).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::replace_of_an_agent_launch_copies_its_stored_launch,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_refuses_a_changed_failed_run_before_creating,
test:crates/farhelm-helm/src/sessions_tests.rs::agent_replace_keeps_the_guard_and_saves_only_relevant_notices,
test:crates/farhelm-helm/src/sessions_tests.rs::plain_replace_of_a_legacy_session_is_refused_with_its_remedy,
test:crates/farhelm-helm/src/sessions_tests.rs::a_yolo_answer_for_another_launch_replaces_nothing, review

### R-JA8WQ: Replace against a sealed environment

Beyond R-SQ92G (Replace's own removal finding the source gone counts as success, and a sealed environment refuses its
create): these are the wire names it maps.

enforced_by: review

### R-D3VHJ: One delete path

The shared entry is `do_delete_session` in `crates/farhelm-helm/src/sessions.rs`, whose teardown a confined agent's
session-only delete also uses; the local cleanup tail Replace runs after inheriting the pin is `forget_deleted_session`.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::delete_session_succeeds_even_when_clearing_the_seen_row_fails, review

### R-2MM5W: The initial prompt's path

The prompt is not inside the stored launch.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_replace_with_body_forwards_its_initial_prompt_to_the_create, review

### R-93WEZ: The open list is read again at open time

The choice or the file can change after hover.

enforced_by: test:crates/farhelm-helm/src/downloads.rs::stat_exposes_open_hint_only_with_native_capability, review

### R-BC6W2: Download staging is cleaned only on quit

An instance of R-7NVTN (crash and force-quit leftovers stay uncovered by default). The desktop app's quit handler
(`crates/farhelm-desktop/src/lib.rs`) removes only this process's own staging directories
(`crates/farhelm-helm/src/downloads.rs`). The temporary file of a configuration export is R-BX66A's.

Accepted: the process that is quitting knows exactly which directories are its own, while a sweep at a later start would
have to tell a live owner's directories from abandoned ones, including those older builds wrote. Leaving these leftovers
is the default the maintainer confirmed on 2026-10-20.

enforced_by: review

### R-71PG1: Tunnel listener binds

Beyond R-QHW81 (a tunnel listens on a port the OS picks, never the remote number): the listener is the embedded helm's.
Address reuse stays off for the kernel-chosen bind as well. If the kernel hands back the remote number by chance, the
helm binds again while holding it.

Why: the remote number could be a port a local program expects (such as 7433, the removed standalone helm's default,
where a signed-in browser kept its helm credential); on macOS a reusable 127.0.0.1 bind may shadow another program's
wildcard listener; BSD-derived kernels check only exact-address clashes when picking a port for a reusable socket.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::tunnel_listener_binds_without_address_reuse,
test:crates/farhelm-helm/src/tunnels.rs::tunnel_takes_a_kernel_chosen_port_never_the_remote_one

### R-8K2DW: Listener lifetime and per-socket routing

Beyond R-C5RDQ (a tunnel is kept in helm memory and survives the agent's stop and restart) and R-PSNSB (a host
disconnect fails new tunnel connections until the host returns): every accepted socket resolves the current coherent
session route again, and the original host and any known installation identity must still match.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::reconnect_uses_the_new_client_for_known_and_identityless_hosts,
test:crates/farhelm-helm/src/tunnels.rs::ownership_checks_preserve_identityless_recovery_without_retargeting, review

### R-N6T5H: The tunnel mutation gate

Deletion cleanup here means that of a successful deletion, and of a session that a late answer or its host's complete
list shows gone (R-05VEM). Whether the list shows that is decided under the gate. Nothing waits for the gate while it
holds a host's cache-write lock, as a refresh does while it commits its list: a configuration import holds the gate
while it waits for those locks (R-DRTZS). The native opener may block in the OS.

enforced_by: test:crates/farhelm-helm/src/tunnels.rs::creation_waiting_on_mutation_gate_cannot_use_stale_consent,
test:crates/farhelm-helm/src/tunnels.rs::revocation_closes_while_native_opener_is_blocked
