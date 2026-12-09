+++
summary = "Named write-only credential catalog and per-host credential delivery: immutable name and kind, revisions, recipe references protecting deletion, nonsecret delivery stamps, slot ordering, connect-hook leases deciding which connections a replacement pushes to, secrets never in Debug, argv or logs."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/store","crates/farhelm-proto/src/gui_api"]
wire_depends = ["crates/farhelm-supervisor"]
implements = ["environments-credentials","environments-recipes","harness-codex","harness-claude","tensorlake-hosts"]

[[owns]]
path = "crates/farhelm-helm/src/credentials_tests.rs"
tag = "move"
reason = "catalog contract tests"

[[owns]]
path = "crates/farhelm-helm/src/credentials.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/agent_endpoints.rs"
tag = "move"
reason = "composition of private launch credentials and managed settings merges"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs"
tag = "move"
reason = "delivery contract tests"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/credential_delivery.rs"
tag = "move"
reason = "per-host credential convergence"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 48 consumer rules for the catalog routes, recipe references, replacement saves, connection leases, warnings, legacy cleanup and the onboarding seed; splitting catalog from delivery is a redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "many one-line delivery rules whose details add little beyond the summary"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "many short internal rules whose details are a sentence or two"
+++

# Credentials: the catalog and delivery

What the GUI, recipes, host setup, the host manager's connect hook and the host feed may rely on from the named
credential catalog and from per-host credential delivery. The product promises are in the environments-credentials,
environments-recipes and tensorlake-hosts parts and the harness-claude and harness-codex parts; a rule here that starts
"Beyond R-..." adds only what this module does past that product rule.

## Summary

**The catalog**

- R-7H2CQ: Credentials are stored in the strict `credentials` table keyed by the immutable name, with an immutable kind,
  the plaintext secret, timestamps and a positive revision.
- R-M952Y: Each replacement increments the revision, even within one timestamp second; a blank save keeps the row;
  revision overflow refuses the replacement and changes nothing.
- R-2SZX8: Each creation gets a hidden immutable UUID, distinct even when a deleted name is reused and kept across
  replacement; it never appears in public metadata.
- R-TG092: The credential routes are protected and split creation (POST, 409 on a name collision) from replacement (PUT,
  404 after deletion), alongside GET and DELETE.
- R-ZB1PF: Credential reads select metadata only, never the secret; a save's acknowledgement reads metadata inside the
  write's own immediate transaction.
- R-TD045: Credential decoder and database diagnostics never reach responses or logs; secret-bearing request types have
  no Debug, and the GUI and UI channel's generic commands omit request bodies from Debug.
- R-FPK9Y: Tokens are at most 4096 visible ASCII bytes, a Codex login must be a JSON object of at most 64 KiB (vendor
  fields kept), and credential requests are capped at 512 KiB.

**Recipe references**

- R-K187S: Credential metadata lists the recipes referring to it, and the same reference query refuses deletion inside
  the delete's immediate transaction.
- R-3W8WF: Recipe create and update check each credential's existence and required kind inside their own immediate write
  transactions; saving a recipe reads credential metadata only.
- R-2V369: Recipes may name a Claude and a Codex login credential, each mutually exclusive with that agent's endpoint;
  neither present means None.

**Saving a replacement**

- R-KZ4DG: A nonblank credential replacement runs commit and push on the owned-handler task, so an HTTP disconnect
  cannot abandon delivery after saving.
- R-VGMBW: A credential replacement waits for delivery at most the helm's host reply bound, counted from its handler's
  start; being saved already, it is not refused, and hosts still being delivered to are reported as not delivered.
- R-4TX2C: A replacement's `SavedCredential` reply acknowledges the committed metadata plus fixed per-host failure
  reasons; create returns the metadata directly.
- R-Y6F9Q: One absolute SSH timeout bounds all candidates, lock waits and remote operations of a replacement push, with
  four hosts processed concurrently.
- R-T15QW: A save reports only failures affecting its selected slots, including an earlier failure that kept a slot from
  running; a save for either entry of the combined launch file reports a failed launch lookup.

**When delivery runs**

- R-HK5RP: Delivery converges at Add, at connection and at credential replacement; Update relies on reconnection to
  apply recipe changes; failures are nonfatal warnings.
- R-2VEEA: The production delivery backend and payload are chosen before manager startup, and provisioning and
  environment providers share one delivery object and backend.
- R-X6A8E: The copied-state check and install-coordinate admission come before credential delivery.
- R-69MR9: Setup records the prepared home and reconciles credentials after install coordinates are admitted but before
  releasing the actor hold.
- R-AY2M8: During host setup, a failed Claude credential lookup is returned to setup, which shows it as a notice on its
  completed credentials step.
- R-FZTH7: Each host's nonsecret delivery record (`hosts.tensorlake_credential_delivery`) is read and written only by
  the delivery component.

**Connections and replacement pushes**

- R-XVWGW: The connect hook registers a counted lifetime lease before any await or credential read and holds it, with
  the tunnel lease, through Connected and serving until Suspend or Remove drops both.
- R-VWMFB: A replacement pushes to every active lease, hooks not yet Connected included, using the connection's
  nonsecret selection snapshot; pending recipe edits wait for a later connection.
- R-MWEF5: A hook that has not loaded its binding reads the committed replacement itself or reports its own delivery
  failure; a skipped push does not supersede that warning.
- R-B4ZQZ: Dropping the final lease cancels in-progress pushes before their next transport poll; a new lifetime gets a
  new generation, so a push on the old one stays cancelled.
- R-GNCXH: Host removal forgets the host's retained delivery runtime state.

**Warnings**

- R-NKVFJ: If either agent's launch-credential lookup fails, delivery leaves the combined file, both launch stamps and
  both legacy settings files alone, reports each failure by agent, and continues to Codex auth and GitHub.
- R-D8H7Z: A failed Codex auth lookup ends the pass before GitHub, unless a launch lookup also failed on that pass, in
  which case GitHub can still finish.
- R-RACCN: Host details report earlier launch-lookup and cleanup warnings alongside a failure that stops the Codex login
  or GitHub step.
- R-6X9Q3: Delivery warnings are ordered by attempt, so an older timeout never replaces a newer result.
- R-B3HPR: Delivery warning changes invalidate the host feed and show in host details, rail color and attention grouping
  regardless of connection phase.
- R-JS8RW: Read and parse failures of agent settings omit file contents and parser details, so tokens stay out of
  progress.

**Codex auth and GitHub**

- R-45Z5G: Codex auth is written to the host's ordinary .codex/auth.json through the private stdin uploader only when
  the selected name, revision or creation UUID changed; its stamp survives Endpoint, None and reconnects.
- R-GHMD9: Delivery never reads auth.json, tests no remote ownership marker, and creates no separate agent home or retry
  task.
- R-EPBZ0: Codex auth delivery is not exactly-once: a remote success with a lost response, or a crash before the local
  stamp, stays ambiguous (known gap).
- R-GEKT5: Without a previous successful GitHub stamp, delivery runs `gh auth setup-git --force --hostname github.com`;
  a missing gh is a fixed warning, and a failure leaves the slot unknown or at its previous stamp.
- R-AE7P0: Selecting None for GitHub edits no Git configuration; there is no helper journal or credential cache.

**Legacy settings cleanup**

- R-Q15H7: Before the launch snapshot is published, a legacy stamp authorizes clearing that agent's old Farhelm settings
  keys; for Codex only an Endpoint stamp counts, and an Absent stamp leaves settings alone.
- R-CN0ND: A host with no legacy stamp records Cleared directly, preserving its image settings.
- R-5QXB1: A failed legacy cleanup keeps its stamp for retry and withholds that agent's entry; the other agent and
  GitHub still proceed, and the warning names the agent.
- R-17FTZ: Before replacing agent settings the uploader compares the destination with what it read; on a mismatch it
  re-reads and merges once, then warns without recording delivery.
- R-6ATJ8: A save that lands between the final comparison and the replacement can be overwritten (accepted).
- R-9VSKP: The cleanup may leave a Claude settings write whose stamp was never recorded (accepted).
- R-DVCKE: The cleanup may leave Claude settings and Codex config on a Tensorlake host set up by v0.36.0 that never
  reconnected under v0.37 through v0.43 and has no delivery record (accepted).

**The Claude onboarding seed**

- R-3BGMC: On recipe hosts a delivery slot adds a missing `hasCompletedOnboarding: true` to ~/.claude.json, and on
  disposable session hosts the home's trust entry, preserving other keys and the home's permissions.
- R-QK8V7: An install or an already satisfied document settles the seed slot; a failure warns and retries on
  reconnection.
- R-VH8QE: A symlinked or non-regular ~/.claude.json that prevents a required update is left in place with the generic
  agent-settings read or install warning, and the slot stays pending and retries on reconnection.
- R-2HNFA: Files over 1 MiB and transfers outlasting the seed's budget stay pending, and a concurrent Claude write can
  be lost (accepted).

## Rules

### R-7H2CQ: The credentials table

Beyond R-P2BMH (credential names and kinds cannot change after creation): the strict `credentials` table is keyed by the
immutable user-chosen name. It stores the immutable kind, the plaintext secret, creation and replacement timestamps and
a positive signed-integer revision.

enforced_by: test:/crates/farhelm-helm/src/credentials_tests.rs::schema_74_upgrade_creates_a_durable_catalog,
test:/crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes

### R-M952Y: Revisions

Beyond R-4G1V6 (an empty replacement keeps the saved value): replacements increment the revision even within one
timestamp second, and blank saves keep the existing row. Overflow refuses the replacement without changing the value.

enforced_by: test:/crates/farhelm-helm/src/credentials_tests.rs::replacement_keeps_identity_and_blank_keeps_revision,
test:/crates/farhelm-helm/src/credentials_tests.rs::codex_accepts_opaque_objects_and_revision_overflow_is_safe

### R-2SZX8: The hidden creation identity

Replacement keeps the UUID. Delivery can use that identity alongside the revision without putting it in public metadata.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::recreation_changes_private_incarnation_while_replacement_keeps_it,
test:/crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes

### R-TG092: The credential routes

Protected `GET /api/credentials`, `POST /api/credentials`, `PUT /api/credentials/{name}` and
`DELETE /api/credentials/{name}` distinguish creation (409 on a name collision) from replacement (404 after deletion).

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:/crates/farhelm-helm/src/credentials_tests.rs::authentication_and_body_limit_refuse_without_echoing_contents

### R-ZB1PF: Reads are metadata only

Beyond R-4G1V6 (Settings never returns a saved secret): read queries select metadata alone. Save acknowledgements read
that metadata inside the same immediate transaction as the write, so a concurrent replacement cannot change the
acknowledged revision.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:/crates/farhelm-helm/src/credentials_tests.rs::concurrent_replacements_acknowledge_distinct_revisions

### R-TD045: Secrets stay out of diagnostics

JSON decoder and database diagnostics never enter responses or logs. Secret-bearing request types have no Debug
implementation. The GUI and UI channel's generic commands omit request bodies from Debug, because either can carry a
credential write.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::authentication_and_body_limit_refuse_without_echoing_contents,
test:/crates/farhelm-proto/src/ui_channel.rs::command_debug_omits_the_request_body, review

### R-FPK9Y: Secret bounds

Beyond R-C0211 (a Codex login is validated only as a JSON object of at most 64 KiB): tokens reuse the visible-ASCII
4096-byte bound. Codex accepts only a JSON object of at most 64 KiB and preserves vendor fields. The 512 KiB request cap
leaves room for the JSON escaping of the bounded pasted file.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::codex_accepts_opaque_objects_and_revision_overflow_is_safe,
test:/crates/farhelm-helm/src/credentials_tests.rs::authentication_and_body_limit_refuse_without_echoing_contents,
review

### R-K187S: References protect deletion

Beyond R-NHFCJ (deleting a credential a recipe uses is refused): credential metadata includes the names of recipes
referring to it, and the same reference query protects deletion inside the delete's immediate transaction.

enforced_by:
test:/crates/farhelm-helm/src/tensorlake/recipes_tests.rs::recipe_reference_admission_and_credential_delete_have_one_winner,
review

### R-3W8WF: Recipes check their credentials transactionally

Beyond R-NHFCJ (recipes refuse missing or wrong-kind credentials): both recipe create and update check existence and the
required endpoint-token, Claude-login, Codex-login or GitHub-token kind inside their own immediate write transactions,
which excludes a competing delete even across independent SQLite connections. Saving a recipe checks metadata alone.

enforced_by:
test:/crates/farhelm-helm/src/tensorlake/recipes_tests.rs::recipe_reference_admission_and_credential_delete_have_one_winner,
review

### R-2V369: Recipe login names

Recipes persist optional `claude_login_credential` and `codex_login_credential` names, each mutually exclusive with that
agent's optional endpoint. Neither present means None.

enforced_by: review

### R-KZ4DG: Delivery after saving cannot be abandoned

A nonblank replacement uses the existing owned-handler task around commit and push.

enforced_by: review

### R-VGMBW: The replacement's reply bound

The host reply bound is the same one the other host-waiting routes answer within. The reply's wording and the delivery
that carries on after it are R-GS2BM.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::the_save_route_answers_at_the_reply_bound_while_a_host_is_held,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_host_is_reported_at_the_reply_bound_while_its_delivery_carries_on

### R-4TX2C: The save acknowledgement

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures,
review

### R-Y6F9Q: One timeout for a replacement push

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_deadline_includes_waiting_for_the_host_lock,
review

### R-T15QW: What a save reports

Beyond R-JGYNP (a failed credential lookup keeps the agents' last delivered credentials and warns per agent): a save for
either entry in the combined file reports the failed launch lookup, because the replacement could not reach the host. A
save reports only failures affecting its selected slots, including an earlier failure that kept a slot from running.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_reports_the_codex_login_failure_that_blocked_it,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::delivered_codex_login_save_leaves_other_failures_in_host_details

### R-HK5RP: Delivery converges at three points

Beyond R-JP9V3 (a failed delivery leaves the connection usable, and only the next connection or replacement retries):
delivery converges at Add, at connection and at credential replacement. Update relies on reconnection to apply recipe
changes. Failures are nonfatal warnings.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::backend_failures_leave_saved_values_and_safe_warnings,
test:/crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::credential_delivery_warning_does_not_abort_tensorlake_setup,
review

### R-2VEEA: One delivery object

Provisioning and environment providers share one delivery object and backend, including when one is explicitly injected.

enforced_by: review

### R-X6A8E: Admission before delivery

enforced_by: review

### R-69MR9: Setup reconciles before releasing its hold

enforced_by: review

### R-AY2M8: A setup-time Claude lookup failure

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_allows_codex_login_rotation_and_reports_a_setup_notice

### R-FZTH7: The delivery record belongs to delivery

The record is the nullable `hosts.tensorlake_credential_delivery` JSON column; it holds nothing secret (R-FBY6W).

enforced_by: review

### R-XVWGW: The connection's lifetime lease

The real connect hook registers the lease before any await or credential read. Its returned resource bundle retains that
lease and the tunnel lease through Connected publication and serving; the actor's existing Suspend and Remove
cancellation path drops both before acknowledging parking.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::actor_hold_cancels_the_real_hook_before_acknowledging_parking,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures

### R-VWMFB: Which connections a replacement reaches

Beyond R-XT92Q (a replacement reaches hosts already using it, connections being acquired included): replacement selects
the active leases, including hooks that have not published Connected, rather than filtering the manager's public phase.
It uses the connection's nonsecret selection snapshot; pending recipe edits wait for a later connection.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_defers_recipe_edits_until_the_next_connection

### R-MWEF5: An unready hook owns its failure

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_early_replacement_does_not_hide_an_unready_connections_timeout

### R-B4ZQZ: The final lease cancels pushes

Beyond R-T5PPV (ending a host's connected phase cancels its pending credential pushes before further transport work):
dropping the final lease cancels in-progress pushes before their next transport poll. A new lifetime gets a new
generation, so a push queued or running on the old one stays cancelled even if the next connection arrives right away.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::last_connection_lease_cancels_an_in_progress_push,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_old_lease_cannot_cancel_a_second_live_connection

### R-GNCXH: Removal forgets runtime state

enforced_by: review

### R-NKVFJ: A failed launch-credential lookup

Beyond R-JGYNP (the host keeps both agents' last delivered launch credentials and warns per affected agent): when either
agent's selected launch credential lookup fails, delivery leaves the combined file, both launch stamps and both legacy
settings files alone. It reports each failed lookup by agent and continues with the separate Codex auth and GitHub
slots.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_allows_codex_login_rotation_and_reports_a_setup_notice

### R-D8H7Z: A failed Codex auth lookup

If the Codex auth lookup also fails on a pass where a launch lookup failed, it is reported too and the GitHub slot can
still finish; without a failed launch lookup, a failed Codex auth lookup still ends the pass before GitHub.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_allows_codex_login_rotation_and_reports_a_setup_notice,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_reports_the_codex_login_failure_that_blocked_it,
review

### R-RACCN: Host details keep earlier warnings

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::delivered_codex_login_save_leaves_other_failures_in_host_details,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment

### R-6X9Q3: Warnings are ordered by attempt

enforced_by: review

### R-B3HPR: Warnings reach the host feed

Beyond R-JP9V3 (a failed delivery turns the host's status and mark amber with a sanitized reason): warning changes
invalidate the host feed and project through host details, rail color and attention grouping, independently of
connection phase.

enforced_by: review

### R-JS8RW: Settings failures never quote the file

enforced_by:
test:/crates/farhelm-helm/src/provisioning/agent_endpoints.rs::incompatible_codex_documents_fail_without_echoing_contents,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::backend_failures_leave_saved_values_and_safe_warnings

### R-45Z5G: Codex auth is seeded only on change

Beyond R-B45ZG and R-THQ98 (the login is written only when it differs from the last successful delivery, and that memory
survives switching to Endpoint or None): the comparison covers the selected name, revision and creation UUID, so a
deleted and recreated name counts as a change. Codex auth goes through the private stdin uploader into the ordinary
.codex/auth.json. Its stamp commits before GitHub and is retained across Endpoint and None. Neither a reconnect nor a
later-slot failure can cause an unchanged seed to overwrite Codex's refreshed file.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_refresh_survives_reconnect_and_mode_changes_until_replacement,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::recreated_codex_login_is_delivered_after_none_preserved_the_old_seed,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_auth_success_is_durable_before_later_github_failure

### R-GHMD9: Delivery never reads Codex's auth file

Beyond R-ZTN67 (after delivery Codex owns and refreshes auth.json, and Farhelm never reads it): delivery also tests no
remote ownership marker and creates no separate agent home or retry task.

enforced_by: review

### R-EPBZ0: Codex auth is not exactly-once

Known gap: a remote success with a lost response, or a process crash before the local stamp commits, remains ambiguous.

enforced_by: review

### R-GEKT5: First GitHub delivery sets up gh

The command is token-free. A missing gh is a fixed warning after the token file is installed, and failure leaves the
slot unknown or at its previous successful stamp. Endpoint stamps committed earlier stay successful.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_without_gh_keeps_the_file_and_retries_only_the_unfinished_slot,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect

### R-AE7P0: None leaves Git alone

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
review

### R-Q15H7: What authorizes the legacy cleanup

Beyond R-XM628 and R-3TB7V (an earlier Farhelm delivery's stamp authorizes one cleanup of Farhelm's old entries in the
agent's settings): before publishing the snapshot, a legacy stamp authorizes clearing the old Farhelm keys for that
agent. For Codex, only an Endpoint stamp records a settings write. An old Absent stamp leaves settings alone.

Why: otherwise an old Claude settings URL can take precedence and receive the new token, and an old Codex settings
bearer can survive a provider override that omits a bearer.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth

### R-CN0ND: No legacy stamp, nothing to clean

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_subscription_reconciles_modes_replacements_and_reconnects

### R-5QXB1: A failed legacy cleanup

The host warning names the affected agent, and credential replacement reports the warning when that agent's selection
uses the replaced name.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_cleanup_failure_preserves_the_claude_slot

### R-17FTZ: Concurrent settings edits

Before replacing agent settings the uploader compares the destination with the bytes it read (or the expected absence).
A mismatch re-reads and merges once; if it conflicts again, it warns without recording delivery, leaving the latest file
for the next connection's retry.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::concurrent_settings_edits_are_merged_once_then_warn_and_retry_on_connect

### R-6ATJ8: The last-moment overwrite

Accepted gap: the final comparison and the replacement are separate steps on the host, so a save between them can still
be overwritten.

Why: closing that gap would need a lock the agents themselves honor.

enforced_by: review

### R-9VSKP: An unrecorded Claude settings write

Accepted gap: the migration accepts leaving a Claude settings write whose stamp was never recorded, for instance after a
crash between the remote write and the local commit.

enforced_by: review

### R-DVCKE: Early Tensorlake hosts

Accepted gap: the migration accepts leaving both Claude settings and Codex config in place on such a host.

Why: Tensorlake is still experimental.

enforced_by: review

### R-3BGMC: The onboarding and home trust seed

Beyond R-BEPWX and R-DJAXT (Farhelm adds Claude Code's missing first-run setting on each recipe host, and seeds the home
trust entry on disposable session hosts): an independent delivery slot uses the settings installer to add
`hasCompletedOnboarding: true` to ~/.claude.json if missing. For a disposable session host it also adds the missing
`hasTrustDialogAccepted: true` to the project entry for the physical login home; Claude inherits that trust in
descendants. Existing keys and the home directory's permissions are preserved.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::disposable_claude_onboarding_adds_only_the_home_trust_key,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_onboarding_retries_without_interrupting_credentials

### R-QK8V7: When the seed is settled

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_onboarding_retries_without_interrupting_credentials

### R-VH8QE: A seed the destination prevents

This applies when the symlinked or non-regular file prevents a required update. An install refusal from the destination
check uses the same one retry as a concurrent edit (R-17FTZ). The warning and retry recur on reconnection while the
destination still prevents seeding.

enforced_by: review

### R-2HNFA: Seed limits

Accepted gap: these leave the slot in the same pending state as R-VH8QE, and a concurrent Claude write between the
comparison and the replacement can be lost.

Why: the seed exists for fresh and disposable recipe hosts, and hosts with large files have already completed
onboarding.

enforced_by: review
