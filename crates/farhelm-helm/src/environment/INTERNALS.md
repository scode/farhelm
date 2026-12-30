# Disposable environments: internals

Rules for changing the environment module: how providers join the seam, the stored shape of environment rows and the
seal, environment Delete's helm side, the shared recipe registry, the Podman provider's place claims, identity checks,
containers and images, and recipe tunnels. The module docs of `crates/farhelm-helm/src/environment/mod.rs` map what
adding a provider requires, layer by layer; read that map before changing provider behavior. The Tensorlake provider's
own build, preparation, sandbox-session and sandbox-removal rules stay in `crates/farhelm-helm/src/tensorlake` and still
apply to that provider. Holding a host's actor during removal and the in-memory seal record are the host manager's
(`crates/farhelm-helm/src/manager`); the stored seal and the deletion proof the store requires are the helm store's
(`crates/farhelm-helm/src/store`).

## Summary

**Adding and dispatching providers**

- R-J4KHV: The provider registry selects providers through an exhaustive method, with no wildcard over providers.
- R-EF34G: Adding a provider requires an implementation and a decision at every exhaustive match.
- R-M46JE: Static methods on the provider kind and the other decision homes are added only when a caller consumes them.

**Bindings and stored rows**

- R-Z0E1E: An environment binding records its reserved name, ownership and provider handle; Podman's handle holds the
  place host, canonical container identity, login user and uid.
- R-STGYN: Registration precedes lazy preparation, so a pending binding with no container ID or admitted install paths
  may lack all login coordinates.
- R-GVT14: Preparation records the login identity, prepared facts, pending-send marker and the place's machine ID and
  UID atomically before the create is sent; a retry keeps the first send's endpoint.
- R-1JPG5: Bindings sent before place identity was recorded keep a null place identity and their previous behavior.
- R-X5N7Y: Exec into an environment container requires its canonical container ID and the complete login identity.
- R-CGHWG: The place-host foreign key has no cascade: deleting a place host never silently deletes the environment rows
  that refer to it.
- R-KTG9B: Sandbox-session ownership is one durable marker on the existing Tensorlake host row.

**The seal and environment Delete**

- R-ZSD2A: The helm accepts a seal reported by a session-owned environment's supervisor as authority to destroy that
  environment, even though a process inside the environment can cause one.
- R-5TV3R: The seal request is the only protocol operation these Delete cases add: no membership RPC, no Resume to count
  sessions, no handshake change, no transparent recovery of failed Replaces.
- R-T4580: On `Deleted` the helm runs the ordinary local forgetting and reports the supervisor's count; on `Sealed` it
  destroys the environment through the host-removal path under the lock it already holds.
- R-44QNG: Session Delete in a sandbox asks its supervisor; on `Sealed`, or for the warned whole-sandbox Delete, the
  helm uses the whole-sandbox removal path, which checks binding and consent, not session count.
- R-Z9MHP: At the inner deadline the helm releases the environment Delete turn and the host's provisioning lock.
- R-R77B1: A late seal is reported through the listing; the late Delete reply does not act on it.
- R-FEHMM: Every machine-deleting removal shows the host as `HostState::Deleting`, with the provider's wording from the
  UI.

**Lifecycle and sandbox sessions**

- R-QHKRK: The ordinary per-host provisioning and lifecycle guard protects conflicting environment work; no
  membership-specific locks or ordering are added.
- R-GBQN7: The ordinary host actor supplies a sandbox session's reconnect, credentials, tunnels, updates and session
  aggregation.
- R-JKVTF: A sandbox launch carries managed-checkout repository and naming intent until the new supervisor connects,
  then uses its ordinary preview, allocation and create admission.

**Shared recipe catalog**

- R-ZFHX4: One recipe catalog serves both providers, keeping separate writers for the definition and the build state.
- R-077A8: The shared catalog extends the Tensorlake recipe storage and validation; existing table names and stored base
  spellings stay compatible.
- R-BHGWH: Existing recipe bases keep their stored spellings `tensorlake_ubuntu`, `image` and `snapshot`.
- R-9C2HG: Recipes are stored one row per name in `tensorlake_recipes`, the definition in `spec_json` and build
  bookkeeping in `state_json`.
- R-7Y3AQ: Recipe reads decode only the columns the caller uses. Updates through the shared recipe writer also require a
  readable definition. A failed fingerprint write leaves the key check's answer intact.
- R-0EC3Q: `RecipeBuilds` owns the in-memory snapshot deletion claims. A save's check and a deletion's claim each happen
  inside one store call, never across a network call, and a claim dropped unsettled counts as unconfirmed.
- R-ZQ3JT: A recipe save writes only `spec_json` and builds write only `state_json`, so an edit racing a build cannot
  drop a billed resource's record.
- R-99W16: Changing a recipe's base or packages keeps the current snapshot and its ownership record; only a successful
  build replaces it and retires the old one.
- R-25N6W: The store refuses to delete a recipe row while `state_json` records a snapshot, builder, retired snapshot,
  set-aside machine or build start; the Delete route cleans those up first.
- R-MB4R4: Per-place recipe state stays in `state_json`, with Podman entries keyed by place-host id.
- R-PW9YW: Podman artifact records are rechecked with `podman image exists` before they are trusted.
- R-TPV1Z: Readiness is a synchronous projection over shared recipe state and the one build registry, with one freshness
  rule for both providers.
- R-4XR99: Work admission reads provider availability directly, and cleanup uses its own ownership records.

**Recipe jobs and deletion**

- R-1GZ1N: Concurrent requests for the same recipe and place join its running build or preparation.
- R-7PZG8: A Podman launch checks for an active job under source exclusion, releases the guard before awaiting it, and
  fails if the joined job fails.
- R-P7V2W: Every Podman preparation, launch or Rebuild runs a fresh place check before writing recipe state, and its
  first write is bound to the settings and claim that passed it.
- R-YYTZ3: Recipe deletion first closes the shared registry's admission for every provider; each provider then cleans
  all its places under that guard.
- R-EGJ9Q: Recipe cleanup waits for active work and cancels only between commands, keeping recorded ownership of partial
  resources.
- R-KHSX4: Recipe deletion attempts every installed provider. Failures keep their records. A cleanup refusal names the
  providers with unresolved resources (detail).
- R-CXHEN: The final store transaction rechecks recipe use and aggregate cleanup state before deleting the catalog row.

**Environment history**

- R-A5HE0: Environment history is a bounded projection admitted in the successful-create transaction from the captured
  request intent, with no foreign key to the disposable host.
- R-5G9C4: Environment history uses a helm-side admission order, because different supervisors' clocks and creation
  sequences are independent.
- R-Z3F5J: Replayed creates cannot change an environment history entry's captured intent or raise its frequency.

**Podman places and claims**

- R-B0FVE: Podman checks run only on local and ordinary SSH hosts, through their base route.
- R-F96FM: SSH Podman checks and place commands skip up to 64 KiB before the stdout start marker and strip the marker
  before parsing output or R-M94MJ proofs. A failed scan never proves absence. See detail for local routes, SSH failure
  precedence and when a greeting or command start marker rules out Forget even on a timeout or SSH failure (R-S6JK2).
  When a host without a recorded machine and account answers but a broken greeting, session limit, dropped connection or
  login shell that never runs the command prevents the check, advise fixing SSH or the remote shell before cleanup.
  Explain noisy SSH `uname -s` and `uname -m` replies without calling the OS or CPU unsupported. Keep startup stdout out
  of logs and agent replies (R-Q0BDK, R-H3RQE).
- R-7TNT4: The check caches a timestamped record of Linux, architecture, the absolute Podman path, `podman info`, a
  working transient user scope, and whether the account lingers (on, off or unknown). An unknown answer never fails the
  check.
- R-A6CS7: A successful identity observation claims the machine and account pair in one transaction, fenced to the
  observed host entry and its connection coordinates.
- R-96VWX: A host entry with no containers, image records or helpers can replace its own claim. On an SSH host with no
  recorded Farhelm identity, a check that finds another machine or account at the saved address replaces the unused
  claim or releases it on a settled refusal, including a duplicate hello. In the same transaction at FULL sync it
  disables the host's container templates, clears its recent container setups and forgets it as the last container host
  used, then bumps the feed (R-7D4YH, R-3FF5Q).
- R-7X33P: An unused twin's claim yields to the verified ordinary owner when the twin's ordinary identity is absent or
  refused; a duplicate hello can verify ownership while the owner is down.
- R-B42MP: A settled Podman twin refusal releases the entry's prior unused claim if machine or account changed, with the
  same effects as replacing it (R-96VWX); a provisional collision keeps the old claim while ownership is checked.
- R-A7PQ3: A managed place check discards its result if the ordinary host actor does not match the saved connection
  settings; a matching actor may be unreachable.
- R-6ZS6K: Fresh preparation needs a current place claim and respects the ordinary host's duplicate, mismatch and
  unverified-identity refusals.
- R-67PGC: Recipe base pulls, helper starts, captures and cleanup use the durable place claim when present, fixed while
  the recipe has artifacts at that place.
- R-6MRBP: Forgetting a gone container host takes host removal's locks for the host and each of its containers, and the
  place-claim publication lock, in R-DRTZS's order and without waiting for a provisioning lock. It checks the machine
  again before it takes the locks other hosts share, so a machine that does not answer holds up no other host. One
  full-sync transaction rechecks what the user was shown before it deletes anything.

**Podman identity checks**

- R-DJVBD: Before a session container's first create, the binding records the claim's machine ID and UID in the guarded
  pending-send write.
- R-5AQEC: Session create, the lifecycle commands that check or remove a recorded container, setup scripts and proxy
  reads inside it, and recipe helpers verify the bound identity in the same shell that runs them (known gaps in
  R-8F68G).
- R-M94MJ: Identity is verified by a nonce with SHA-256 `check` and `proof` digests; a mismatched shell exits 125 before
  the command, and the helm uses output only after a valid proof.
- R-PZCF1: Without the proof, an existence result leaves status and cleanup unanswered, and recovery does not resend the
  create.
- R-420ZY: Private input still reaches whatever answers the route; it is not withheld until the proof arrives (known
  gap).
- R-PPSYS: Most runtime lookups compare the cached check's identity with the bound one; a mismatch refreshes the check
  once before refusing, so a destination that reaches the recorded machine again recovers.
- R-8F68G: Three provisioning routes do not yet pass the bound identity and trust the last cached check (known gap; list
  in detail).
- R-96JHS: Leftover discovery and Delete read the place's stored claim before anything can probe the route, and bind
  their commands to it.
- R-4H1R8: Podman place identity checks are cheap sanity checks against a moved SSH destination. They do not defend
  against concurrent SSH configuration edits or a hostile account on the wrong host.

**Podman containers**

- R-W163T: Container lifecycle commands run on the place host, through its route.
- R-P76PV: `podman run` and `podman start` run inside `systemd-run --user --scope --collect`, keeping conmon and the
  network helper out of the helm's cgroup and the SSH login.
- R-2CNX9: Podman runs by absolute path with every `FARHELM_*` variable and `TMUX`, `TMUX_PANE` and `TMUX_TMPDIR`
  stripped from its environment.
- R-6CG5G: Container names and owned image tags carry the helm tag, and labels include `farhelm.helm=<tag>` and
  `farhelm.role=session|build|prepare`. Image helper names start with `farhelm-build-` or `farhelm-prepare-` to match
  their role.
- R-DPNHH: Two helms or test runs never reuse each other's builder, preparer or image names, because Podman storage is
  per Unix account.

**Podman images, proxies and Rebuild**

- R-V68N9: Managed Ubuntu bootstraps a digest-pinned Ubuntu image without systemd, installing systemd, sudo, curl, git
  and bash and a linger-enabled sudo login user, then commits.
- R-N5E9X: The shared readiness checks require systemd running or degraded, apt and the build tools.
- R-X7F83: Every systemd container run passes `--systemd=always`, since a commit does not keep that run flag.
- R-VK9Z3: Preparation installs normally, then stops the supervisor, removes its whole state directory, clears
  `/etc/machine-id` and stops the preparer cleanly before `podman commit`.
- R-QZZZ4: A custom container image supplies its reference and a login user that already exists in it (R-XSY62), and
  must meet the same readiness contract.
- R-T55K8: The managed Ubuntu digest and login user are implementation choices, not specified.
- R-FV4SS: Proxy variables come from the place host's systemd user manager; builds get the check's observation in their
  private environment and the preparer imports it in memory.
- R-Q0BDK: Raw user-manager environment output (`busctl` / `systemctl --user show-environment`) stays private; Podman
  probe, place, and build failures surface bounded, control-escaped command stderr, exit status, and OS/timeout errors
  with proxy URL userinfo/passwords (and any Farhelm-supplied secrets) masked, leaving `no_proxy` and unauthenticated
  proxy hosts readable. Verified place errors omit machine IDs, UIDs and check/proof digests. When remote shell startup
  noise hides a non-manager-environment command's start marker or corrupts `uname -s`, GUI-only check failures may also
  quote a control-escaped excerpt of that stdout, stopping at the first NUL and applying the same masking and challenge
  scrubbing before the 128-byte cut. See detail for short passwords, transformed credentials and an `@` in a proxy URL's
  path. The proxy-directory read during image capture omits status and both streams. A missing login user is reported by
  name instead of status. When a run with `--entrypoint /sbin/init` exits 127 and stderr names `/sbin/init`, name
  missing systemd before the status and stderr.
- R-QXJ36: Image helpers never write the boot `environment.d` file, and every capture removes it first, refusing the
  capture if removal fails.
- R-G3FTE: A prepared image built on an older release's software image still carries that image's proxy file,
  credentials included, in its layers until a Rebuild (accepted).
- R-ARS4Z: At container creation the helm rereads the user manager, disables Podman's proxy inheritance and writes the
  variables into the container user's `environment.d`.
- R-JC4FD: A Podman Rebuild forces both the software build and the preparation.
- R-XAA0M: Replacement images stay owned in the retirement record until one edit under source exclusion publishes the
  pair and records the superseded images. Keep the removed helper's ID and start until the write that reserves the next
  helper after bootstrap or, on Rebuild, reserves the preparer or publishes the pair. Failure cleanup, retry and recipe
  Delete clear the record on confirmed removal.
- R-JG8M4: A failed Rebuild removes its staged images and keeps the previous pair, subject to the ordinary freshness and
  existence checks; a ready place also reports the Rebuild failure.
- R-5TAAM: Recipe deletion cleans owned images at every place it still records before forgetting their records;
  forgetting a gone host has already dropped that place's.

**Podman leftovers**

- R-G7968: Leftover removal rechecks canonical identity, this helm's labels and the absence of row, recipe or active-job
  references.
- R-14XRN: Image removal is non-forcing and label-checked; an image still in use stays recorded for later cleanup.
- R-4M6VS: User-owned base images stay separate from Farhelm's committed layers.
- R-ABRRK: Leftovers are found by Podman's label-filtered listing at every place whose cached check found Podman
  working, also one refused for new work (R-CWJ7Q), and at every place an environment row or a recipe's recorded images
  or helpers refer to; the reply names every other container host.

**Outbound tunnels**

- R-PNGPJ: The connected-resource hook snapshots recipe or ordinary SSH host tunnels once for its `SupervisorClient`. A
  `TunnelLease` owns the claim worker on that connection. Unreadable settings mean Failed with no claim. On ordinary SSH
  hosts register the credential lease before awaiting the tunnel read, even though tunnels work independently.
- R-6D95X: Leaving the connected phase, a hold, row removal or actor abort drops the tunnel lease, ending its worker,
  claiming connection and tunnel view; there is no release message.
- R-53E23: The actor races tunnel hook acquisition against its nudge, so a hold cancels a pending recipe or SSH host
  tunnel read instead of starting listeners after teardown.
- R-38PM3: Tunnel health invalidates the fleet feed independently of supervisor health.
- R-59EJJ: The tunnel worker claims all configured ports and shows Up only after the correlated successful reply.
- R-S6T33: A failed tunnel bind retries after 1, 2 and 4 seconds, doubling up to 30, while the same host connection
  stays live.
- R-9BTSJ: An unanswered tunnel claim times out after 30 seconds and retires the connection.
- R-6AJ10: A claim lasts until its connection ends. Recipe edits wait for the next connection, even through retries.
  Changing an ordinary SSH host's tunnels reconnects a connected host immediately and leaves disconnected hosts alone.
- R-J4A4R: Resolve each accepted tunnel connection against the worker's recipe or SSH host snapshot. Refuse an unknown
  port without dialing and bound a known port's dial at 10 seconds.
- R-V21RX: An unreachable tunnel destination fails only that accepted connection.
- R-EZG5K: Tunnel relays use the shared relay pump; pending dials and relays stay within the client's ingress bound and
  end together with the lease.
- R-VV5QV: Tunnel relays ride the supervisor connection's transport and teardown, using the host's ordinary SSH
  configuration, with no SSH forwarding or extra connection.
- R-9WQ9W: Through Tensorlake's gateway a dead helm's stdin EOF ends its stdio session, and the supervisor drops that
  connection's listeners and sockets first.
- R-V1376: The supervisor connection's heartbeat and stdin watchdog (R-6E396) also end tunnel listeners when the helm
  goes silent. No tunnel-specific heartbeat or watcher keeps a sandbox awake.

## Rules

### R-J4KHV: Exhaustive provider selection

enforced_by: review

### R-EF34G: What a new provider requires

enforced_by: review

### R-M46JE: Static methods only for a consumer

The other decision homes are those of R-0GR9Q.

enforced_by: review

### R-Z0E1E: What a binding records

Tensorlake keeps its existing sandbox and create facts. Podman's login user and uid are what exec needs.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::container_registration_roundtrips_pending_and_canonical_id,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tensorlake_host_decodes_with_its_binding

### R-STGYN: Pending bindings

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::container_registration_roundtrips_pending_and_canonical_id

### R-GVT14: The atomic pending-send write

enforced_by:
test:crates/farhelm-helm/src/store/podman.rs::pending_login_and_selected_facts_are_admitted_atomically_before_send,
test:podman/tests.rs::lost_session_create_records_login_and_refuses_an_automatic_second_run

### R-1JPG5: Bindings from before place identity

Beyond R-S51VJ (containers created before Farhelm recorded the container host's identity use the previous check on the
current route): their stored place identity stays null.

enforced_by: review

### R-X5N7Y: What exec needs

enforced_by: review

### R-CGHWG: No cascade from a place host

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::place_removal_names_all_referring_containers, review

### R-KTG9B: Sandbox-session ownership

Beyond R-Z0E1E (the generic binding): the marker is added without rebuilding `hosts`, and the existing columns keep the
recipe, the chosen reserved-prefix name, the canonical sandbox ID and the recorded create facts.

enforced_by:
test:crates/farhelm-helm/src/store.rs::session_sandbox_registration_persists_ownership_without_changing_defaults

### R-ZSD2A: The seal is trusted

The helm accepts the seal as authority to destroy that environment after a restart as well.

enforced_by: review

### R-5TV3R: The seal is the only new operation

enforced_by: review

### R-T4580: Acting on the supervisor's answer

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_delete_with_other_sessions_left_keeps_the_environment,
test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment

### R-44QNG: Sandbox session Delete

Beyond R-GMSJ7 (when the supervisor cannot be asked, the client offers the warned whole-environment Delete): the warned
Delete and `Sealed` both call the existing whole-sandbox removal path.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::session_delete_destroys_the_whole_suspended_sandbox_with_explicit_consent,
test:crates/farhelm-helm/src/agent_requests.rs::the_last_sessions_delete_destroys_the_environment

### R-Z9MHP: Releasing the turn and the lock

enforced_by: review

### R-R77B1: Late seals come from the listing

enforced_by: review

### R-FEHMM: Machine-deleting removals show Deleting

The state is shown through the connection hold.

enforced_by: review

### R-QHKRK: The ordinary guard

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_holds_routing_and_excludes_removal, review

### R-GBQN7: Sandbox sessions use the ordinary host actor

Beyond R-QNERE (a sandbox session's host uses the ordinary host machinery): the ordinary host actor supplies its
reconnect, credentials, tunnels, updates and session aggregation.

enforced_by: review

### R-JKVTF: Managed checkouts in a new sandbox

Beyond R-QXVS1 (after confirmed creation, an agent, clone or hook failure is an ordinary session error): confirmed
creation keeps the ordinary terminal clone, hook and error behavior.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_recipe_checkout_binds_its_new_machine_preview_before_one_create

### R-ZFHX4: One catalog, two writers

enforced_by: test:crates/farhelm-helm/src/environment/recipes_tests.rs::updates_write_the_spec_and_never_the_build_state

### R-077A8: Compatibility with the Tensorlake storage

Beyond R-BHGWH (existing bases keep their stored spellings): the table keeps its name, `tensorlake_recipes`.

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::shared_bases_preserve_stored_tags_and_provider_compatibility,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::old_tensorlake_state_loads_without_a_podman_map

### R-BHGWH: Stored base spellings

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::shared_bases_preserve_stored_tags_and_provider_compatibility

### R-9C2HG: The recipes table

Protected recipe routes store the recipes there. `state_json` holds the helm's snapshot-build bookkeeping.

enforced_by: test:crates/farhelm-helm/src/store.rs::migrating_from_v70_adds_the_tensorlake_recipes_table

### R-7Y3AQ: Reading part of a recipe

The recipe list needs both columns and reports a decode error in either (R-W991D). The shared recipe writer decodes both
columns before updating build state. Forgetting a gone container host removes the place directly from the recorded state
(R-6MRBP). When an unreadable definition prevents the key check from recording a saved key's fingerprint (R-VT9RJ,
R-A9HEB), the helm logs the failure and still reports the entries the typed key could not confirm.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_host_template_replaces_a_sandbox_template_below_it,
test:crates/farhelm-helm/src/tensorlake/tunnels.rs::retries_recover_with_the_original_recipe_until_the_next_connection,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_includes_snapshots_of_an_unreadable_recipe,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::an_unreadable_row_fails_the_listing_with_its_decode_diagnostic,
review

### R-0EC3Q: Snapshot deletion claims

The store's single connection puts saves and claims in order, so neither needs a lock of its own across the database
write. Settled claims are capped so they cannot grow without limit. Active claims are never evicted. The claims stay out
of `HelmStore` because it holds storage only.

enforced_by: test:crates/farhelm-helm/src/environment/build.rs::snapshot_claims_remember_unconfirmed_deletions,
test:crates/farhelm-helm/src/environment/build.rs::overlapping_snapshot_claims_keep_the_strongest_evidence,
test:crates/farhelm-helm/src/environment/build.rs::snapshot_claim_limit_never_evicts_active_deletions,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
review

### R-ZQ3JT: Separate writers

Beyond R-ZFHX4: a recorded snapshot or builder ID is the only record of a billed Tensorlake resource, which is why no
recipe edit may drop one.

enforced_by: test:crates/farhelm-helm/src/environment/recipes_tests.rs::updates_write_the_spec_and_never_the_build_state

### R-99W16: A changed base keeps the snapshot

Beyond R-8T4SM (changing a recipe's base keeps the built snapshot until a successful rebuild replaces it): packages
count too, the ownership record stays, and the replaced snapshot moves to the retired list.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::switching_to_an_image_keeps_the_snapshot_until_rebuilt

### R-25N6W: The store keeps billed resources' records

Why: no path may forget a billed resource unless the user chose to after a warning (R-G6YCY). That choice drops the
record first, and this check still applies.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_store_refuses_to_forget_a_recipe_with_billed_resources,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::every_owned_podman_resource_blocks_recipe_removal,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::every_preparation_ownership_record_requires_cleanup

### R-MB4R4: Per-place state

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::podman_places_round_trip_independently_of_tensorlake_state

### R-PW9YW: Recheck Podman artifacts

Why: a host may have been reinstalled or its storage removed.

enforced_by: review

### R-TPV1Z: Readiness is a projection

The projection also makes an exhaustive decision over places.

enforced_by: review

### R-4XR99: Admission and cleanup read their own sources

Work admission does not read the Settings projection (R-Y8CT1).

enforced_by: review

### R-1GZ1N: Joining running work

enforced_by: test:podman/tests.rs::shared_admission_joins_lazy_work_and_deletion_waits_for_its_boundary,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::concurrent_consumers_join_and_fresh_reuse_creates_nothing

### R-7PZG8: A launch joining a job

Beyond R-6ECXQ (the first launch at a container host builds what is missing and ensures a fresh prepared image): the
check happens before the launch picks a prepared image, and releasing the guard lets the job publish or clean up. Later
launches apply the ordinary freshness and existence checks to the retained pair.

enforced_by: test:podman/failure_tests.rs::launch_joins_rebuild_and_only_success_replaces_the_working_pair

### R-P7V2W: A fresh place check first

The first write is not bound to a new lookup of the host.

enforced_by: test:podman/tests.rs::first_helper_write_refuses_removed_retargeted_or_replaced_probe_place,
test:podman/tests.rs::a_route_changed_after_admission_refuses_the_first_ownership_write

### R-YYTZ3: Deletion closes admission first

The deletion admission excludes new builds, preparations and source selection, and each provider cleans its recorded and
live places. Both providers share the same registry instance.

enforced_by: test:podman/tests.rs::shared_admission_joins_lazy_work_and_deletion_waits_for_its_boundary

### R-EGJ9Q: Cancelling cleanup

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::recipe_deletion_cancels_preparation_and_cleans_both_roles,
review

### R-KHSX4: Every provider is attempted

Podman's cleanup runs before Tensorlake's. If it does not finish, Tensorlake still checks which entries need consent,
but forgets nothing and deletes no current snapshot. Keep the user's answer while another confirmation is pending. On an
ordinary failure, report every provider with unresolved resources, even those the user agreed to forget. Reachable
current snapshots kept only because Podman did not finish are still in use and do not count as unresolved.

enforced_by: test:podman/failure_tests.rs::recipe_delete_names_each_failed_provider,
test:podman/failure_tests.rs::recipe_delete_keeps_current_snapshots_until_both_questions_are_answered

### R-CXHEN: The final recheck

enforced_by: test:recipes_tests.rs::final_recipe_delete_names_remaining_providers, review

### R-A5HE0: Environment history admission

Beyond R-9E7MH (recent setups keep the recipe, container host, explicit agent and repository-or-home intent after
Delete): the entry keeps recipe and place, the explicit structured selection and the accepted repository-or-home intent.

enforced_by:
test:crates/farhelm-helm/src/store.rs::environment_history_survives_host_delete_and_replay_preserves_intent,
test:crates/farhelm-helm/src/store.rs::environment_history_uses_explicit_selection_and_accepted_repository

### R-5G9C4: One admission order

enforced_by: test:crates/farhelm-helm/src/store.rs::environment_history_has_one_bounded_order_across_places

### R-Z3F5J: Replays leave history alone

enforced_by:
test:crates/farhelm-helm/src/store.rs::environment_history_survives_host_delete_and_replay_preserves_intent,
test:crates/farhelm-helm/src/store.rs::environment_history_adoption_replay_preserves_newer_defaults

### R-B0FVE: Where Podman checks run

Beyond R-KKFCJ (an environment host cannot itself host containers): environment hosts are never checked.

enforced_by: review

### R-F96FM: Remote shell output on container hosts

Local places stay unmarked. SSH places skip up to 64 KiB before the command's marker. A session-limit refusal (R-3WMEJ)
and other SSH failures at exit 255 take precedence over startup output. A failed scan fails before the proof check, so
it never proves absence (R-PZCF1). A host whose startup output prevented the identity check answered but did not confirm
its identity, even if the check timed out or SSH reported a failure after the greeting. Without a recorded machine and
account, either that greeting or the SSH command's start marker rules out Forget at both checks, even on timeout or SSH
failure (R-S6JK2). If the host answers but a broken greeting, session limit or dropped connection prevents that check,
or its login shell exits without running the command (even silently and with status 0, but not with a silent 255, which
looks like SSH's own failure), advise fixing SSH or the remote shell before cleanup. Unexpected text mixed into an SSH
`uname -m` reply gets the same explanation as for `uname -s`, without adding an excerpt to Settings or the launcher.

enforced_by: test:podman_probe.rs::greetings_precede_both_the_place_check_and_its_proof,
test:podman_probe.rs::an_unmatched_greeting_never_answers_a_place_command,
test:podman_probe.rs::ssh_failures_take_precedence_over_an_unmatched_greeting,
test:podman_probe.rs::a_noisy_or_missing_os_reply_is_not_a_non_linux_host,
test:podman_probe.rs::a_noisy_architecture_reply_is_not_an_unsupported_cpu,
test:podman_probe.rs::a_refused_launch_keeps_the_remedy_and_only_the_desktop_gets_the_greeting,
test:forget_host/tests.rs::a_greeting_is_an_answer_but_does_not_confirm_a_machine,
test:forget_host/tests.rs::a_greeting_before_a_stall_also_counts_as_an_answer,
test:forget_host/tests.rs::a_greeting_before_an_ssh_failure_also_counts_as_an_answer,
test:forget_host/tests.rs::an_interrupted_check_still_rules_out_forget_without_a_recorded_identity

### R-7TNT4: What the check caches

Beyond R-CNTV1 (the background check records Linux, architecture, version, machine and account, and each requirement,
with a timestamp).

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::podman_info_requires_version_rootless_and_systemd_cgroup_v2,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::only_a_clear_off_warns_and_no_reading_makes_a_host_unusable,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::a_stuck_lingering_read_does_not_hold_up_the_check

### R-A6CS7: Claiming a place

Beyond R-31EF2 (new containers and image builds use one host entry per machine and account): the check reads the machine
ID and numeric account from one command through the host's route, and the fence includes the configured install paths.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::podman_place_claim_follows_the_supervisor_only_when_unused,
test:crates/farhelm-helm/src/store/podman.rs::podman_place_claim_rejects_a_probe_from_before_a_retarget

### R-96VWX: An unused claim can move

Beyond R-H69T6 (a claim that still holds containers, images or helpers stays in place for cleanup): for example, after
the user's SSH configuration sends the same destination to another machine. The claim, the templates, the recent setups
and the last-used container host change in one transaction, and the feed is bumped (R-3FF5Q).

An SSH entry can reach a duplicate installation before recording its first identity. If the check finds that its machine
or account changed, it releases the unused claim and clears the same choices. The duplicate still cannot claim the new
place or start containers there (R-EC0HD).

Editing the entry's address or its Tailscale setting deletes the unused claim, so the next check records a new one and
leaves templates and recent setups alone (R-T9NMW).

Accepted gap: an entry with no recorded claim, such as one whose claim the verified owner took (R-7X33P), has nothing to
compare, so reaching another machine later disables nothing.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::podman_place_claim_follows_the_supervisor_only_when_unused,
test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync,
test:crates/farhelm-helm/src/store.rs::container_choices_survive_protected_claims_and_route_edits,
test:crates/farhelm-helm/src/environment/podman_probe.rs::a_moved_claim_is_announced_before_publication_unlocks,
test:crates/farhelm-helm/src/environment/podman_probe.rs::duplicate_hello_releases_a_moved_claim_without_taking_the_new_place

### R-7X33P: The verified owner takes an unused claim

Beyond R-H69T6.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::verified_supervisor_takes_unused_place_from_refused_incumbent,
test:crates/farhelm-helm/src/environment/podman_probe.rs::verified_supervisor_takes_unused_place_from_third_host_duplicate,
test:crates/farhelm-helm/src/environment/podman_probe.rs::duplicate_hello_settles_place_for_unreachable_supervisor

### R-B42MP: A twin refusal and the old claim

Beyond R-31EF2: keeping the old claim during a provisional collision means a new reference made between the two
transactions still protects the place.

enforced_by: test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync

### R-A7PQ3: A check against the wrong actor

A matching actor is unreachable when the host only runs Podman, and that is not a mismatch.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::refresh_waits_for_the_actor_matching_the_saved_install

### R-6ZS6K: Preparation needs a current claim

Beyond R-EC0HD (a refusal for a duplicate, changed or unverified installation also prevents new work through that host).

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::ordinary_identity_mismatch_refuses_container_admission,
test:crates/farhelm-helm/src/environment/podman_probe.rs::unreadable_identity_only_refuses_new_work

### R-67PGC: Recipe work uses the durable claim

enforced_by: test:podman/tests.rs::recipe_artifacts_keep_their_place_reachable_until_cleanup,
test:podman/tests.rs::cold_recipe_cleanup_uses_the_place_claim_it_establishes,
test:podman/tests.rs::moved_place_refuses_build_and_preserves_recipe_artifacts

### R-6MRBP: Forgetting a gone container host

It refuses while a recipe job runs at that place, or while a recipe with images or helpers there is being deleted. The
transaction deletes the container rows, the place's entry in every recipe's state, the claim and the host row, and
retires emptied groups (R-C17C9). It refuses if the containers, the recipes or the claim differ from those shown.
Teardown is all of host removal's, for each deleted ID (R-74XK6, R-GNCXH), including closing its localhost tunnels and
forgetting its seal record (R-9WKD8). Tailscale routes are retired last, after the shared locks are released, as R-DRTZS
does.

enforced_by: test:forget_host/tests.rs::work_in_progress_refuses_a_forget_at_once,
test:forget_host/tests.rs::a_slow_forget_holds_up_no_other_host,
test:forget_host/tests.rs::a_change_during_the_last_check_is_caught_by_the_write,
test:forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host,
test:forget_host/tests.rs::a_failed_write_drops_nothing,
test:forget_host/tests.rs::a_podman_check_in_flight_is_withdrawn_with_the_host

### R-DJVBD: Identity before the first create

Beyond R-VJVZW (the helm records the container host's machine and account before the create and verifies both on the
connection that runs it).

enforced_by:
test:crates/farhelm-helm/src/store/podman.rs::pending_login_and_selected_facts_are_admitted_atomically_before_send

### R-5AQEC: Same-shell verification

The shell is the local or SSH shell that runs the command. Three provisioning routes do not yet pass the bound identity
(R-8F68G).

enforced_by: test:crates/farhelm-helm/src/environment/podman_probe.rs::absence_needs_a_same_shell_place_proof, review

### R-M94MJ: Check and proof digests

The helm sends a per-command nonce and a `check` digest, SHA-256 over a domain tag, the nonce, the machine ID and the
UID, so the recorded machine ID stays at the helm. A shell whose machine or account differs exits 125 before the command
runs. One that matches prints a `proof` digest over the same values under another domain tag, which the helm recomputes
and requires before it uses the exit status or output. Echoing the nonce back proves nothing.

enforced_by: test:crates/farhelm-helm/src/environment/podman_probe.rs::absence_needs_a_same_shell_place_proof, review

### R-PZCF1: No proof, no answer

Beyond R-8HYVR (status checks leave the container's state unanswered when the machine or account cannot be verified):
cleanup is left unanswered too, and recovery does not resend the create.

enforced_by: test:crates/farhelm-helm/src/environment/podman_probe.rs::absence_needs_a_same_shell_place_proof

### R-420ZY: Private input before the proof

Private input is, for example, credentials sent with a command.

enforced_by: review

### R-PPSYS: A moved destination recovers

Beyond R-KWVGX: the lookups covered are those for an existing container or recipe artifact.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::runtime_refreshes_once_for_a_moved_identity_and_recovers_when_it_returns,
test:podman/tests.rs::moved_container_place_keeps_the_session_and_offers_delete_retry

### R-8F68G: Routes that trust the cache

The three routes are a new session container's install target, a recipe helper's user-manager preparation, and a recipe
helper's image preparation. The list shrinks as routes are bound.

enforced_by: review

### R-96JHS: Leftover work binds to the stored claim

Beyond R-A4AXM (if an SSH alias changes outside Farhelm, cleanup of a container with a recorded machine and account
still requires that identity).

enforced_by: test:podman/tests.rs::leftover_cleanup_is_bound_to_the_claim_stored_before_the_route_moved

### R-4H1R8: Identity checks are sanity checks

For Podman place identity checks only, Farhelm adds no significant complexity to guard against concurrent SSH
configuration edits or a hostile account on the wrong host reading what Farhelm sends it (R-420ZY). R-0T985 separately
covers the user changing a host's alias or destination in `~/.ssh/config` while Farhelm operates.

enforced_by: review

### R-W163T: Lifecycle commands on the place host

enforced_by: review

### R-P76PV: Scoped Podman processes

Each wrapped command carries a reserved environment name and a per-attempt nonce.

Why: it keeps conmon and the container's network helper outside the helm's cgroup and a remote SSH login's lifetime.

enforced_by: review

### R-2CNX9: A clean Podman environment

The variables are stripped before Podman can initialize shared Podman processes.

enforced_by: review

### R-6CG5G: Names, tags and labels

Beyond R-DBW0W (the reserved ownership labels are this helm's `farhelm.helm=<tag>` with a `farhelm.role` of `session`,
`build` or `prepare`): session and helper container names and every owned image tag carry the helm tag. Image helper
container names start with `farhelm-build-` or `farhelm-prepare-`, matching their role. Settings → Containers uses the
name with the role to recognize a temporary helper (R-DNXMR), so changing the format changes that check too.

enforced_by: test:podman/tests.rs::interrupted_helper_send_retains_name_and_revalidates_collision_labels,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::names_fit_tensorlake_grammar, review

### R-DPNHH: No shared names between helms

enforced_by: review

### R-V68N9: The managed Ubuntu bootstrap

The image is fully qualified as well as digest-pinned and bootstraps in a non-systemd container; the login user gets
passwordless sudo, and linger is enabled before committing.

enforced_by: review

### R-N5E9X: Readiness checks

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_names_the_container_or_sandbox_that_failed,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_requires_systemd_and_preparation_empties_the_machine_id

### R-X7F83: `--systemd=always` on every run

enforced_by: review

### R-VK9Z3: Preparing a container image

Beyond R-DMMTA (prepared snapshots carry no supervisor state, so each clone creates its own identity): preparation uses
the common installer and the login-manager and linger setup, verifies the state directory's absence after removing it,
and a clone learns its identity through the ordinary hello.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_requires_systemd_and_preparation_empties_the_machine_id,
test:crates/farhelm-helm/src/provisioning/tensorlake_backend.rs::snapshot_cleanup_preserves_boot_install_and_removes_whole_state

### R-QZZZ4: Custom container images

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::missing_init_reports_systemd_and_settles_only_an_absent_helper,
review

### R-T55K8: Unpinned choices

enforced_by: review

### R-FV4SS: Where proxy values come from

enforced_by: test:podman/failure_tests.rs::cold_build_sends_exact_proxy_values_only_as_private_input,
test:crates/farhelm-helm/src/environment/podman_probe.rs::probe_falls_back_to_exact_systemctl_environment

### R-Q0BDK: What a failed Podman command can show

In `script_with_proxy` (on both non-zero exit and transport/timeout failure), mask the userinfo and password (when at
least four characters) of every authenticated proxy URL passed to the script, plus any Farhelm-supplied secret, rather
than masking `no_proxy`/`NO_PROXY` entries or unauthenticated proxy hostnames. The login is found by the last `@` of the
whole value as well as by the last `@` of its host part, so a password containing `/`, `?` or `#` is masked too.
Accepted gap: a proxy URL with an `@` later in its path can have its host hidden along with it, even without a login.
Accepted gap: exact-string masking cannot catch a tool that prints a transformed credential (for example,
percent-decoded). Verified place commands keep `R-M94MJ`'s and `R-PZCF1`'s proof rules and never include raw
machine-ID/UID values or check/proof digests in errors.

Keep unexpected command output in Hosts and Copy under R-H3RQE. Outside that detail, ordinary failures quote only status
and stderr. Manager-environment reads omit both streams everywhere. Other commands without a check keep the status and
masked stderr and never quote startup stdout. An image build or preparation failure puts the failed step's name before
the status and stderr, with the exceptions in R-6ECXQ. Failures to verify the place, session limits, shell startup
output and manager-environment reads keep their own fixed explanation, with or without the step's name before it. The
proxy-directory read during image capture shows neither its status nor either stream. When the login lookup finds no
such account (`getent` exits 2 without a signal and both streams are empty), the message names the missing account
instead of the status. When starting a container with `--entrypoint /sbin/init` fails with exit status 127 and stderr
naming `/sbin/init`, the message names missing systemd before the status and stderr.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::missing_init_reports_systemd_and_settles_only_an_absent_helper,
test:podman_probe.rs::failed_probe_and_place_command_quote_only_status_and_stderr,
test:podman_probe.rs::even_a_noisy_manager_read_keeps_both_streams_private,
test:podman/tests.rs::a_noisy_proxy_directory_read_keeps_only_the_startup_advice,
test:podman_probe.rs::a_greeting_is_scrubbed_before_it_is_cut,
test:podman_probe.rs::ssh_failures_take_precedence_over_an_unmatched_greeting,
test:podman_probe.rs::an_unmatched_greeting_never_answers_a_place_command,
test:podman_probe.rs::a_refused_launch_keeps_the_remedy_and_only_the_desktop_gets_the_greeting,
test:podman_probe.rs::manager_read_errors_never_quote_either_environment_command,
test:podman/tests.rs::a_failed_setup_script_shows_its_error_with_proxy_values_masked,
test:podman/tests.rs::proxy_passwords_with_url_delimiters_are_masked,
test:podman/tests.rs::proxies_without_a_special_password_keep_their_hosts_readable,
test:podman/failure_tests.rs::cold_provider_command_failures_cleanup_each_reachable_phase,
test:podman/failure_tests.rs::failed_initial_proxy_restart_leaves_installation_unadmitted, review

### R-QXJ36: No boot proxy file in captures

Beyond R-W0PQ8 (images Farhelm builds for a recipe do not keep the building host's proxy settings): so no container
created from a new capture boots with the build host's proxies.

enforced_by: test:podman/failure_tests.rs::image_builds_write_no_boot_proxy_file_and_scrub_before_each_capture,
test:podman/failure_tests.rs::a_failed_boot_proxy_scrub_refuses_the_capture

### R-G3FTE: Older software images keep their proxy file

Beyond R-W0PQ8 (an image an earlier release built, and any image prepared on top of it since, keeps the proxy settings
until a Rebuild): the prepared image hides the file the same way, but shares the software image's layers, which keep it,
credentials included, in the host account's Podman storage.

Why: the maintainer accepted this rather than force legacy rebuilds.

enforced_by: test:podman/failure_tests.rs::a_prepared_image_built_on_an_older_software_image_drops_its_boot_proxy_file

### R-ARS4Z: Proxy settings at creation

Beyond R-XJNJ2 (a container inherits its host's user-manager proxy variables at creation, for its user manager and every
session): the helm reads the user manager again at creation and uses `--http-proxy=false`.

Why: PID 1's container environment alone does not reliably reach its user manager; writing `environment.d` makes each
session's proxy inheritance deterministic and independent of the helm's or SSH command's incidental environment.

enforced_by: test:podman/failure_tests.rs::a_new_session_boots_with_only_the_current_proxies,
test:podman/failure_tests.rs::creation_proxy_restart_follows_admission_across_fresh_and_recovered_creates

### R-JC4FD: Rebuild forces both steps

enforced_by: review

### R-XAA0M: Replacement images and retirement

Beyond R-APDPJ (a superseded owned image is removed once no container uses it).

When a job advances from bootstrap to the software build, the next reservation replaces the removed helper's canonical
ID and start in one write. Rebuild does the same when it advances to preparation and clears the preparer's record when
it publishes the pair. This keeps a stop between stages visible (R-Y8CT1). Failure cleanup, retry and recipe Delete
clear the record once they confirm removal. Retry can settle an absent canonical ID immediately, even when a reserved
name would still need time to rule out a late create.

enforced_by: test:podman/failure_tests.rs::launch_joins_rebuild_and_only_success_replaces_the_working_pair,
test:podman/failure_tests.rs::rebuild_keeps_a_helper_record_until_it_publishes_both_images,
test:podman/tests.rs::retry_clears_a_recent_canonical_helper_after_confirming_absence

### R-JG8M4: A failed Rebuild

Beyond R-0YRVA (on failure the previous images stay and a ready place says new sessions use them): the staged images are
removed, and a ready place reports the Rebuild failure as well as that new sessions use the previous image.

enforced_by: test:podman/failure_tests.rs::launch_joins_rebuild_and_only_success_replaces_the_working_pair, review

### R-5TAAM: Recipe deletion cleans images first

Beyond R-APDPJ.

enforced_by:
test:crates/farhelm/tests/e2e/podman_environments.rs::real_local_environment_lifecycle_and_owned_image_cleanup, review

### R-G7968: Rechecks before leftover removal

Beyond R-DBW0W (leftover cleanup requires both ownership labels): removal is a provider-owned operation.

enforced_by: test:podman/tests.rs::a_second_ssh_route_cannot_list_or_delete_a_recorded_container_as_an_orphan,
test:podman/tests.rs::incomplete_session_rows_are_listed_and_refuse_rowless_cleanup

### R-14XRN: Non-forcing image removal

enforced_by: test:podman/tests.rs::retired_images_wait_for_users_and_never_force_user_storage

### R-4M6VS: User base images are not Farhelm's

Beyond R-APDPJ: Farhelm's cleanup never treats a user-owned base image as its own.

enforced_by: test:podman/tests.rs::retired_images_wait_for_users_and_never_force_user_storage

### R-ABRRK: Finding leftovers

enforced_by: test:podman/tests.rs::a_leftover_listing_names_every_container_host_it_did_not_ask, review

### R-PNGPJ: The connected-resource hook

Both providers and ordinary SSH hosts use the same worker with the connection actor's client. On ordinary SSH hosts,
credential delivery needs its route before the tunnel read can block (R-XVWGW). The tunnel read still runs when
credential delivery is unavailable. An unreadable list never authorizes even a partial set of listeners.

enforced_by: review

### R-6D95X: Dropping the lease

There is no separate SSH process either.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs::dropping_a_real_lease_closes_its_claim_and_held_connection,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_holds_end_tunnels_and_resume_reads_the_recipe_again

### R-53E23: A hold cancels hook acquisition

The read can still be waiting on storage when a hold arrives. Parking must not leave a read that can start listeners
later, whichever settings supplied the mappings.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::actor_hold_cancels_the_real_hook_before_acknowledging_parking,
review

### R-38PM3: Tunnel health and the fleet feed

enforced_by: review

### R-59EJJ: Claiming the ports

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs::a_claim_on_a_closed_client_ends_without_publishing,
review

### R-S6T33: Bind retries

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnels.rs::retries_recover_with_the_original_recipe_until_the_next_connection

### R-9BTSJ: Unanswered claims

Why: cancellation cannot establish whether the supervisor installed listeners.

enforced_by: review

### R-6AJ10: A claim belongs to its connection

Every retry uses the same port list and destinations. Changing or clearing an ordinary SSH host's list ends the
connection instead of replacing the mappings underneath a worker (R-4QT1V). A recipe edit leaves the worker alone.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs::a_real_retry_keeps_the_original_ports_and_destination_after_a_recipe_edit,
test:crates/farhelm-helm/src/tensorlake/tunnels.rs::retries_recover_with_the_original_recipe_until_the_next_connection,
test:crates/farhelm/tests/e2e/tcp_relays.rs::ssh_host_tunnels_follow_identity_and_the_live_connection,
test:crates/farhelm-helm/src/manager.rs::ssh_tunnel_saves_during_dial_and_before_publication_replace_obsolete_connections

### R-J4A4R: Dialing only the connection's snapshot

For destinations in either snapshot (R-DP4DG), the helm removes IPv6 display brackets before resolution.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs::an_unknown_accepted_port_is_refused_without_dialing_the_recipe_destination,
test:crates/farhelm-helm/src/tensorlake/tunnels.rs::destination_uses_the_recipe_host_without_ipv6_display_brackets

### R-V21RX: An unreachable destination

The tunnel and the host connection stay up.

enforced_by: review

### R-EZG5K: Relays and their bounds

The shared relay pump provides credit, directional EOF and cancellation; the worker's owned task set holds the pending
dials and relays.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_relay_tests.rs::several_recipe_connections_cross_credit_windows_and_half_close_independently

### R-VV5QV: Relays use the supervisor connection

The ordinary SSH configuration includes ProxyJump; no SSH forwarding directive is interpreted.

enforced_by: review

### R-9WQ9W: A dead helm through the gateway

The supervisor drops them before unrelated teardown waits.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnel_process_tests.rs::tunnel_and_listener_end_when_the_owning_helm_exits

### R-V1376: A silent helm

The supervisor connection's heartbeat and watchdog cover the listeners too (R-6E396, R-RXATZ). Disconnecting leaves no
separate connection to keep a sandbox awake.

enforced_by: review
