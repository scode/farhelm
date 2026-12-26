+++
summary = "Named write-only credential catalog and per-host credential delivery: immutable name and kind, revisions, recipe and ordinary SSH host references protecting deletion, host credential saves, nonsecret delivery stamps, slot ordering, connect-hook leases deciding which connections a replacement pushes to, secrets never in Debug, argv or logs."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/client","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/gui_api"]
wire_depends = ["crates/farhelm-supervisor","crates/farhelm-supervisor/src/service"]
implements = ["environments-credentials","environments-recipes","environments-containers","harness-codex","harness-claude","session-creation","sessions-restart","tensorlake-hosts","hosts-connection","hosts-ui","settings-and-preferences"]
implements_rules = ["R-2CQ24"]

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
kind = "summary"
reason = "46 rule summaries come to 8.6 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Credentials: the catalog and delivery

What the GUI, recipes, host setup, host credential saves, the host manager's connect hook and the host feed may rely on
from the named credential catalog and from per-host credential delivery. The product promises are in the
environments-credentials, environments-recipes and tensorlake-hosts parts, the hosts-connection part (adopting a new
identity clears an ordinary SSH host's delivery state and warnings, R-NQMYN), the hosts-ui part (a delivery warning
joins the hosts attention list, R-JPHQX) and the harness-claude and harness-codex parts; a rule here that starts "Beyond
R-..." adds only what this module does past that product rule.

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
- R-ZB1PF: Ordinary credential reads select metadata only, never the secret (only the explicit opt-in configuration
  export bundle carries stored secrets); a save's acknowledgement reads metadata inside the write's own immediate
  transaction.
- R-TD045: Decoder diagnostics on secret-bearing credential JSON never reach responses or logs (host credential choices
  carry names and URLs only, R-M6FBY), and database diagnostics never reach HTTP responses; local helm logs may record
  SQLite/OS I/O errors without stored secret values. Secret-bearing request types have no Debug, and the GUI and UI
  channel's generic commands omit request bodies from Debug.
- R-FPK9Y: Tokens are at most 4096 visible ASCII bytes, and credential requests are capped at 512 KiB.

**References from recipes and hosts**

- R-K187S: Credential metadata lists the recipes and ordinary SSH hosts referring to it, and the same reference query
  refuses deletion inside the delete's immediate transaction.
- R-3W8WF: Recipe create and update, and an ordinary SSH host's credentials save, check each credential's existence and
  required kind inside their own immediate write transactions; such a save reads credential metadata only.

**Saving a replacement**

- R-KZ4DG: A nonblank credential replacement, and an ordinary SSH host's credentials save, run commit and push on the
  owned-handler task, so an HTTP disconnect cannot abandon delivery after saving.
- R-VGMBW: A credential replacement or host credentials save waits for delivery at most the helm's host reply bound,
  counted from its handler's start; being saved already, it is not refused, and hosts still being delivered to are
  reported as not delivered.
- R-4TX2C: A replacement's `SavedCredential` reply acknowledges the committed metadata plus per-host failure reasons
  (including bounded non-secret command diagnostics, OS I/O errors or parser locations, never secret values or raw file
  content); create returns the metadata directly.
- R-Y6F9Q: One absolute timeout bounds all candidates, lock waits and remote operations (SSH commands or supervisor
  requests) of a replacement push, with four hosts processed concurrently.
- R-T15QW: A save reports only failures affecting its selected slots, plus a failure that ended the pass before a
  selected slot could run; a launch failure alone is not a GitHub save's to report, or the other way round. A save for
  either entry of the combined launch file reports a failed launch lookup or a failure to send that file.

**Host credential saves**

- R-M6FBY: `PUT /api/hosts/{id}/credentials` replaces an ordinary SSH host's choices (16 KiB cap, shape checked before
  locking, 409 on installation-identity mismatch), serializing under the host write lock through publication, then
  delivering outside the lock and reporting delivery separately (R-KRECB; refusals and order in detail).

**When delivery runs**

- R-HK5RP: Delivery converges at Add, at connection (every ordinary SSH host, configured or not; a never-reconciled
  host's first pass writes or removes both files, removing both when nothing is selected), at credential replacement and
  at an ordinary SSH host's credentials save; Update relies on reconnection to apply recipe changes; failures are
  nonfatal warnings.
- R-VFXDK: After user confirmation (R-T95MM) and before opening the supervisor connection for a take-over, durably
  record that cleanup is due. Make both of a managed host's credential files unknown (clear its Claude launch and GitHub
  stamps; Codex's stays, for Setup), or mark the local host. Without that no take-over is sent. The local host gets both
  removals at each connection until both are confirmed, best effort and logged only. A restart cannot lose the cleanup.
- R-2VEEA: The production delivery backend and payload are chosen before manager startup; provisioning, environment
  providers and the connection manager share one delivery object, which reaches ordinary SSH hosts over their supervisor
  connection.
- R-X6A8E: The copied-state check and install-coordinate admission come before credential delivery.
- R-69MR9: Setup records the prepared home and reconciles credentials after install coordinates are admitted but before
  releasing the actor hold.
- R-AY2M8: During host setup, a failed Claude credential lookup is returned to setup, which shows it as a notice on its
  completed credentials step.
- R-FZTH7: Each host's nonsecret delivery record (`hosts.tensorlake_credential_delivery`) is read and written at runtime
  only by the delivery component, except that identity adoption removes its state-file stamps. A schema upgrade may
  rewrite or remove stamps for retired credentials or invalidate stamps to force reconciliation (R-VRQS8). Schema 111
  invalidates tokenless Claude launch stamps on recipe and ordinary SSH hosts. Schema 115 invalidates every environment
  host's Claude launch and GitHub stamps once, and schema 119 every ordinary SSH host's, so credentials and copies left
  behind earlier are removed.

**Connections and replacement pushes**

- R-XVWGW: The credential connect hook registers a counted lifetime lease before any await of its own or credential read
  and holds it, with the tunnel lease, through Connected and serving until Suspend or Remove drops both; every connected
  ordinary SSH host holds one, and deliveries use the newest live lease's client.
- R-VWMFB: Credential replacements push to every active lease (including hooks not yet Connected) from its nonsecret
  selection snapshot, updating ordinary SSH snapshots in commit order under the host write lock and re-reading stored
  choices under the delivery mutex before sending (ordering and gap in detail).
- R-MWEF5: A hook that has not loaded its binding reads the committed replacement itself or reports its own delivery
  failure; a skipped push does not supersede that warning.
- R-B4ZQZ: Dropping the final lease cancels in-progress pushes before their next transport poll; a new lifetime gets a
  new generation, so a push on the old one stays cancelled.
- R-GNCXH: Host removal and identity adoption forget the host's retained delivery runtime state, warnings included.
  Adoption does so before invalidating the host feed.
- R-S8F1D: An ordinary SSH host Farhelm no longer reaches (removed; uninstalled, which keeps the data directory; or the
  old machine after the host's entry adopts another machine's identity) keeps the credential files Farhelm delivered in
  its supervisor's state directory until a helm connects that supervisor again and reconciles them (accepted).
  Containers dropped by **Forget this host** (R-S6JK2) keep theirs too, and no helm may ever reconcile them (accepted).
  So does a sandbox forgotten without a confirmed deletion (R-ZSN74), if it still exists.

**Warnings**

- R-NKVFJ: If either agent's launch-credential lookup fails, delivery leaves the combined file, both launch stamps and
  both legacy settings files alone, reports each failure by agent, and continues to GitHub.
- R-RACCN: Host details report every warning and failure of a delivery pass together (first-run setup, launch lookup,
  legacy cleanup, the launch file and GitHub), including a slot that runs out of time. A pass left to a newer connection
  reports nothing (R-0FYHC), and one cut off while waiting for Farhelm's own lock or database reports only the timeout.
- R-6X9Q3: Delivery warnings are ordered by attempt, so an older timeout never replaces a newer result.
- R-B3HPR: Delivery warning changes invalidate the host feed and show in host details regardless of connection phase;
  they turn rail color amber unless a blocking (red) phase keeps its own, and appear in the attention list unless a row
  that outranks them takes the host (R-2CZJV).
- R-JS8RW: Read failures of agent settings report bounded, control-escaped command stderr and exit status (never file
  contents); parse failures report the structural error kind and line/column without quoting file content or secret
  values.

**GitHub**

- R-GEKT5: On an environment host whose GitHub stamp is not a known token stamp when a token is delivered, delivery runs
  `gh auth setup-git --force --hostname github.com` once the token file is in place and its old temporary copies are
  gone; a missing gh skips it and completes the slot. A failure, including a copy that cannot be removed, leaves the
  slot unknown, so the next delivery sends or removes the token file again. Ordinary SSH hosts never run it.
- R-AE7P0: Selecting None for GitHub edits no Git configuration; there is no helper journal or credential cache.

**Legacy settings cleanup**

- R-Q15H7: Before the launch snapshot is published, a legacy stamp authorizes clearing that agent's old Farhelm settings
  keys: for Claude any stamp other than Cleared counts, while for Codex only an Endpoint stamp counts and an Absent
  stamp leaves settings alone.
- R-CN0ND: A host with no legacy stamp records Cleared directly, preserving its image settings.
- R-5QXB1: A failed legacy cleanup, including one that runs out of time, keeps its stamp for retry and withholds that
  agent's entry, rewriting or removing the launch credentials file even when its contents are unknown. If the launch
  slot has no time left, the file waits for the next delivery. The other agent proceeds unless the file cannot be sent,
  and GitHub proceeds either way unless the pass itself ended (R-0FYHC). The warning names the agent in each case,
  except when the whole pass is cut off while waiting for Farhelm's own lock or database.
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
- R-VH8QE: A symlinked or non-regular ~/.claude.json that prevents a required update is left in place with a warning
  naming that cause (symlink or non-regular file prevents seeding), and the slot stays pending and retries on
  reconnection.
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
test:/crates/farhelm-helm/src/credentials_tests.rs::token_bounds_and_revision_overflow_leave_the_value_unchanged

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

Beyond R-4G1V6 (Settings never returns a saved secret): ordinary read queries select metadata alone. Besides delivery,
which resolves the secret it sends (R-FBY6W), only a configuration export reads stored secrets: every export copies the
whole database into a private scratch copy, and one without credentials deletes them there before packing (R-GTD84);
with credentials opted in, the bundle the helm answers carries them, and the desktop app writes it to the user's file
without parsing it (R-BX66A). Save acknowledgements read that metadata inside the same immediate transaction as the
write, so a concurrent replacement cannot change the acknowledged revision.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:/crates/farhelm-helm/src/credentials_tests.rs::concurrent_replacements_acknowledge_distinct_revisions

### R-TD045: Secrets stay out of diagnostics

Decoder errors on secret-bearing JSON can quote the submitted value and stay out of responses and logs. Storage failures
get fixed HTTP 500 replies. The helm may log local SQLite and OS I/O errors through `tracing`, without raw secret-column
values. Errors from a supplied configuration database stay private (R-XQSR9). Secret-bearing request types have no Debug
implementation. The GUI and UI channel's generic commands omit request bodies from Debug, because either can carry a
credential write.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::authentication_and_body_limit_refuse_without_echoing_contents,
test:/crates/farhelm-helm/src/credentials_tests.rs::storage_warnings_include_sqlite_errors_but_never_secret_json,
test:/crates/farhelm-helm/src/config_routes_tests.rs::local_bundle_io_errors_reach_only_the_log,
test:/crates/farhelm-proto/src/ui_channel.rs::command_debug_omits_the_request_body, review

### R-FPK9Y: Secret bounds

Tokens reuse the visible-ASCII 4096-byte bound, and a credential request body is capped at 512 KiB.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::token_bounds_and_revision_overflow_leave_the_value_unchanged,
test:/crates/farhelm-helm/src/credentials_tests.rs::authentication_and_body_limit_refuse_without_echoing_contents,
review

### R-K187S: References protect deletion

Beyond R-NHFCJ (deleting a credential a recipe uses is refused): credential metadata includes the names of recipes
referring to it (`used_by`) and the display names, alias else destination, of ordinary SSH hosts whose own choices name
it (`used_by_hosts`). The same reference query protects deletion inside the delete's immediate transaction: while either
list is non-empty, deletion is refused as in use.

enforced_by:
test:/crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_reference_admission_and_credential_delete_have_one_winner,
test:/crates/farhelm-helm/src/hosts.rs::an_ssh_hosts_credential_choices_save_and_block_deleting_what_they_name, review

### R-3W8WF: Saves check their credentials transactionally

Beyond R-NHFCJ (recipes refuse missing or wrong-kind credentials): recipe create and update, and an ordinary SSH host's
credentials save, check existence and the required endpoint-token or GitHub-token kind inside their own immediate write
transactions, which excludes a competing delete even across independent SQLite connections. Both use one reference
check, so they cannot drift apart. Such a save checks metadata alone.

enforced_by:
test:/crates/farhelm-helm/src/environment/recipes_tests.rs::recipe_reference_admission_and_credential_delete_have_one_winner,
test:/crates/farhelm-helm/src/hosts.rs::host_credential_saves_refuse_names_the_catalog_does_not_hold_with_that_kind,
review

### R-KZ4DG: Delivery after saving cannot be abandoned

A nonblank replacement, and a host credentials save (R-M6FBY), use the existing owned-handler task around commit and
push.

enforced_by: review

### R-VGMBW: The replacement's reply bound

The host reply bound is the same one the other host-waiting routes answer within. The reply's wording and the delivery
that carries on after it are R-GS2BM. A host credentials save reports a delivery not finished within the bound in its
reply (R-M6FBY).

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
either entry in the combined file reports the failed launch lookup, because the replacement could not reach the host.
The same holds when the file itself could not be sent. A failed legacy cleanup is reported only for the agent it names
(R-5QXB1). Otherwise a save reports only failures affecting its selected slots. A launch failure does not stop the
GitHub slot (R-0FYHC), so a GitHub save reports one only when it ended the pass: an error before either slot, or a
refusal because a newer connection has replaced this one.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_succeeds_despite_a_failed_launch_write,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_reports_a_pass_stopped_by_replaced,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_replaced_answer_preserves_the_launch_result_on_ssh,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_github_upload_preserves_the_launch_result,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_claude_save_does_not_report_a_codex_cleanup_failure

### R-M6FBY: Saving a host's credentials

The route is owned (R-97TAW), names credentials without their values and caps its body at 16 KiB. It requires the
installation identity from the start of editing (R-KRECB). Explicit null means the registry must still have no identity.
A body that does not decode (including an omitted identity) gets 400 with the JSON decode diagnostic, since the route
carries only credential names and endpoint URLs, never secret values. Invalid selections and missing or wrong-kind
catalog references also get 400. The local host, an environment host or a changed identity get 409. An unknown host
gets 404. That includes an ordinary SSH host whose row Add has written but whose write lock does not exist yet. The host
is still invisible to clients and Add can still roll the row back (R-1A68K). Each refusal writes nothing.

The host write lock covers the identity and reference checks in the write transaction, the commit, the update of the
connection's selection snapshot (R-VWMFB) and the host feed bump. Shape checks run before it. Adoption holds the same
lock through its reset, forgetting the old selection and publishing the change (R-NQMYN, R-GNCXH). A save that commits
first is reset. A save for the old installation that arrives later cannot restore the choices.

Delivery runs outside the lock so a slow host never holds up registry writes. The reply bound runs from the handler's
start (R-VGMBW). Delivery reads the stored choices itself (R-VWMFB). On an ordinary SSH host it skips Claude's
onboarding seed and the legacy settings cleanup and never runs gh's Git setup, so it writes only Farhelm's own files in
the supervisor's state directory (R-AHMF8).

The reply reports delivery of the choices this save committed, even if the returned host view has since changed.
Confirmation requires a successful pass for those choices on that installation, with at least one file synchronization
acknowledged (including a removal). An unchanged file can keep its stamp. Skipping the whole delivery, losing the
connection, delivering a later selection or timing out cannot confirm this save. A later connection proves nothing about
the earlier delivery.

enforced_by:
test:/crates/farhelm-helm/src/hosts.rs::an_ssh_hosts_credential_choices_save_and_block_deleting_what_they_name,
test:/crates/farhelm-helm/src/hosts.rs::a_failed_reconnect_does_not_confirm_an_interrupted_credential_save,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_delayed_save_cannot_use_a_reconnects_lease,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::push_host_delivers_the_newest_saved_choices,
test:/crates/farhelm-helm/src/hosts.rs::host_credential_saves_refuse_names_the_catalog_does_not_hold_with_that_kind,
test:/crates/farhelm-helm/src/hosts.rs::a_host_credential_save_requires_the_identity_even_before_first_contact,
test:/crates/farhelm-helm/src/hosts.rs::adopting_a_new_identity_resets_the_hosts_credential_choices,
test:/crates/farhelm-helm/src/hosts.rs::an_adoption_settles_the_hosts_state_before_it_invalidates,
test:/crates/farhelm-helm/src/manager.rs::adoption_preserves_concurrent_retirement_when_revival_fails,
test:/crates/farhelm-helm/src/hosts.rs::only_ordinary_ssh_hosts_take_credential_choices, review

### R-HK5RP: When delivery converges

Beyond R-JP9V3 (a failed delivery leaves the connection usable, and for recipe hosts, only the next connection or
replacement retries): delivery converges at Add, at connection, at credential replacement and at an ordinary SSH host's
credentials save. Update relies on reconnection to apply recipe changes. Failures are nonfatal warnings.

Every connected ordinary SSH host runs a delivery pass at connection, whether or not it has choices. A NULL delivery
record means this helm has never reconciled the host, so with nothing selected the first pass removes both state files
and records its stamps; after that, a host nobody configured sends nothing at connection until its stamps are made
unknown again, for example by a take-over (R-VFXDK) or a schema step (R-FZTH7).

Why: the supervisor's state directory may still hold files from an earlier registry entry for the same machine (removing
a host leaves its supervisor untouched, R-NJ35R) or from another helm, and the supervisor would hand them to every
launch.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::backend_failures_leave_saved_values_and_safe_warnings,
test:/crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::credential_delivery_warning_does_not_abort_tensorlake_setup,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_unconfigured_ssh_hosts_first_connect_removes_both_files_once,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_119_reconciles_both_ssh_files_once_and_retries_failed_cleanup,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_re_added_ssh_hosts_first_connect_removes_files_left_from_before,
review

### R-VFXDK: Take over reconciles the state files

Once the user confirms Take over (R-T95MM), but before the helm opens the supervisor connection for it, the helm drops
the `claude_environment` and `github` stamps from the host's delivery record and commits that, under the host's delivery
lock and within the connection attempt's budget (R-D77PC). Both files being unknown is the record that cleanup is due,
so it survives a lost reply, an edit or a restart, and the next connection's pass writes or removes both files.
`codex_environment` stays: Setup reads it to leave an installed combined file alone (R-WPGZ2), and Claude's unknown
stamp already makes a connection send that file for both agents. Identity adoption still drops all three (R-KYHFQ). If
the write fails, the attempt fails before it opens the supervisor connection, no take-over is sent and the approval
stays for the next attempt. If the take-over does not go through, or the host cannot be reached, the cost is one
repeated delivery, or one needless removal on the local host. After a power loss the write can be lost like any other
recent one (R-ZVRRD).

The local host has no managed credentials and no stamps. The same step commits a "cleanup due" mark in its row instead.
While the mark is set, each connection sends removals of both files (R-QXX9C) before the host is shown connected, side
by side and bounded together by one command timeout. The mark is cleared when both are confirmed (R-YRX91). Failures are
logged with fixed text and leave the connection usable.

Why: until the take-over another helm owned the supervisor and may have changed or removed those files, so this helm's
stamps may not say what is on disk, and a stamp match would skip a file that needs rewriting. This helm never delivers
to the local host, so a credential file there serves none of its choices.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_take_over_settles_credential_files_whatever_the_stamps_say,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_prepared_take_over_resends_both_files_even_after_a_restart,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::setup_leaves_a_combined_launch_file_alone_after_a_failed_take_over,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_prepared_local_take_over_removes_both_files_even_after_a_restart,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::refused_local_removals_stay_due_and_omit_supervisor_diagnostics,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::unanswered_local_removals_give_up_together_and_stay_due,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::forgetting_stamps_keeps_the_local_cleanup_mark,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::no_take_over_is_sent_while_its_cleanup_cannot_be_recorded,
test:/crates/farhelm-helm/src/manager.rs::a_failed_take_over_save_keeps_approval_but_retry_checks_for_duplicates,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_take_over_attempt_cut_short_before_its_hello_keeps_the_approval,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::failed_cleanups_after_a_take_over_still_remove_the_launch_file,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_take_over_removal_retries_locally_without_a_warning,
review

### R-2VEEA: One delivery object

Provisioning, environment providers and the connection manager share one delivery object, including when one is
explicitly injected. Environment hosts are reached through its provisioning backend; ordinary SSH hosts through their
connection's supervisor client with `SyncCredentialFile`, in the same pipeline of slots, stamps, warnings, leases and
generations.

enforced_by: review

### R-X6A8E: Admission before delivery

enforced_by: review

### R-69MR9: Setup reconciles before releasing its hold

enforced_by: review

### R-AY2M8: A setup-time Claude lookup failure

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_leaves_github_available_and_reports_a_setup_notice

### R-FZTH7: The delivery record belongs to delivery

The record is the nullable `hosts.tensorlake_credential_delivery` JSON column; it holds nothing secret (R-FBY6W).
Ordinary SSH hosts keep their record in the same column. The local host has no delivery, so its record holds only the
mark that cleanup after a take-over is due (R-VFXDK). Identity adoption removes the record's state-file stamps in the
adoption's own transaction (R-KYHFQ), because they describe files written to the install being replaced.

These schema upgrades in `store.rs` depend on the record's JSON field names (R-VRQS8).

- Schema 107 (`REMOVE_SUBSCRIPTION_LOGINS`) sets `Subscription` stamps at `$.claude_environment` and
  `$.codex_environment` to null (unknown). At `$.claude` and `$.codex` it changes `Subscription` to `Absent`, which
  still authorizes Claude settings cleanup and leaves Codex settings alone (R-Q15H7). It removes `$.codex_auth` without
  touching `~/.codex/auth.json` on the host.
- Schema 109 sets every known `$.claude_environment` stamp on a recipe host to null. Even a `Cleared` stamp can predate
  a delivery the helm never recorded. This forces a refresh of the shared launch file without changing either agent's
  settings stamps.
- Schema 111 sets `$.claude_environment` to null wherever `$.claude_environment.Endpoint.credential` is JSON null. The
  stamp cannot distinguish an empty token from the placeholder (R-ZCNA5). Recipe hosts and ordinary SSH hosts both need
  the shared file refreshed on reconnect. The `json_valid` guard skips malformed records. Replaying the step would
  invalidate current tokenless stamps too.
- Schema 115 sets every known `$.claude_environment` and `$.github` stamp on an environment host to null, so its next
  connection writes or removes both files and removes leftover copies. Earlier releases could record a stamp that did
  not match the host. `$.codex_environment` stays, since it still guards early setup. Ordinary SSH hosts are not
  touched. gh's Git helper setup therefore runs once more where a token is selected (R-GEKT5). The `json_valid` guard
  skips malformed records.
- Schema 119 sets every known `$.claude_environment` and `$.github` stamp on an ordinary SSH host to null, so its next
  connection writes or removes both files over the supervisor connection, which also removes leftover copies (R-4FXJF,
  R-42X20). No host setup or gh setup runs and no agent or Git settings are edited there (R-2DMB9).
  `$.codex_environment` stays. The `json_valid` guard skips malformed records.

enforced_by:
test:/crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
test:/crates/farhelm-helm/src/store.rs::schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_111_refreshes_tokenless_claude_on_recipe_hosts_once,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_111_refreshes_tokenless_claude_on_ssh_hosts_once,
test:/crates/farhelm-helm/src/store.rs::schema_115_forgets_every_environment_hosts_deliveries_once,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_115_removes_credentials_an_earlier_release_left_behind_once,
test:/crates/farhelm-helm/src/store.rs::schema_119_forgets_every_ordinary_ssh_hosts_deliveries_once,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_119_reconciles_both_ssh_files_once_and_retries_failed_cleanup,
review

### R-XVWGW: The connection's lifetime lease

The credential connect hook (the environment provider's, or for an ordinary SSH host the delivery service's own)
registers the lease before any await of its own and before reading any credential. Steps the connection takes before
calling the hook, such as the local host's removals (R-VFXDK), may await first. Its returned resource bundle retains
that lease and the tunnel lease through Connected publication and serving; the actor's existing Suspend and Remove
cancellation path drops both before acknowledging parking. Every connected ordinary SSH host registers a lease carrying
its connection's supervisor client, whether or not the host has choices, so a later save or replacement can push to it
at once. Deliveries use the client of the newest live lease; a lease that ends withdraws its own client, so when old and
new leases overlap during a reconnect and the newer one ends first, deliveries go back to the older connection, and with
no lease left the host has no route. The supervisor takes a delivery handed back that way only if the newer connection
never delivered: once it has, the supervisor answers the older connection Replaced (R-4FXJF), and with no newer lease
live that is a failed push, reported with the slot's failure and a host warning (R-0FYHC in the credentials internals)
until a later connection delivers it.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::actor_hold_cancels_the_real_hook_before_acknowledging_parking,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_newer_connection_ending_hands_delivery_back_to_the_older_one

### R-VWMFB: Which connections a replacement reaches

Beyond R-XT92Q (a replacement reaches hosts already using it, connections being acquired included): replacement selects
the active leases, including hooks that have not published Connected, rather than filtering the manager's public phase.
It uses the connection's nonsecret selection snapshot; pending recipe edits wait for a later connection.

An ordinary SSH host has no recipe snapshot. Its connection's pass reads the stored choices under the host's delivery
mutex (R-MPQRS) and caches them, and each credentials save (R-M6FBY) sets the snapshot to the choices it committed while
it still holds the host write lock, without waiting for its delivery pass, so between saves the snapshot follows commit
order. A pass whose read was in flight while a save set the snapshot leaves it alone. Identity adoption resets the
choices and forgets the host's runtime state, snapshot included (R-GNCXH). A replacement selects such a host by that
snapshot; its push re-reads the stored choices under the mutex and refreshes the snapshot, and if they do not use the
credential (a save committed while the push waited, whose own pass follows), it sends nothing and leaves the host's
warning alone.

Accepted gap: a save whose own delivery pass gives up unfinished (its deadline passes while it waits for the mutex or
the supervisor) can leave the file of a credential the save withdrew on the host until the next connection or save, and
a replacement of that credential does not reach the host to remove it, since the snapshot does not use it. The save
reports the timeout as its delivery failure, and the host's warning shows it. A pass cancelled because the connection
ended is followed by the next connection's pass.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::route_replacement_covers_the_hook_publication_gap_and_reports_failures,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::replacement_defers_recipe_edits_until_the_next_connection,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_replacement_reaches_a_token_a_save_selected_even_when_the_saves_pass_gave_up,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_replacement_waiting_while_a_save_withdraws_the_token_sends_nothing,
test:/crates/farhelm-helm/src/hosts.rs::a_host_credential_save_updates_the_replacement_snapshot_before_delivering

### R-MWEF5: An unready hook owns its failure

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_early_replacement_does_not_hide_an_unready_connections_timeout,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_unrelated_replacement_does_not_hide_an_ssh_save_passs_failure

### R-B4ZQZ: The final lease cancels pushes

Beyond R-T5PPV (ending a host's connected phase cancels its pending credential pushes before further transport work):
dropping the final lease cancels in-progress pushes before their next transport poll. A new lifetime gets a new
generation, so a push queued or running on the old one stays cancelled even if the next connection arrives right away.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::last_connection_lease_cancels_an_in_progress_push,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_old_lease_cannot_cancel_a_second_live_connection

### R-GNCXH: Removal and adoption forget runtime state

Adoption forgets it before the host feed is invalidated, so a warning about the old install never shows against the new
identity (R-NQMYN).

enforced_by: test:crates/farhelm-helm/src/hosts.rs::adopting_a_new_identity_clears_the_hosts_credential_warning, review

### R-S8F1D: Unreached hosts keep delivered files

Accepted gap: three ways leave the `agent-credentials` and `github-token` files Farhelm delivered in an ordinary SSH
host's supervisor state directory with no helm reconciling them. Removing the host leaves its supervisor untouched
(R-NJ35R). Uninstalling Farhelm there keeps the data directory, which is that state directory (R-D9RM5). When the host's
entry adopts another machine's identity, the helm delivers to the new install from then on and no longer reaches the old
machine through that entry; adoption drops only the stamps that described the old install's files (R-KYHFQ), and sends
nothing to the old machine.

No helm starts a new process there until a helm connects that supervisor again, and that connection reconciles them: as
an ordinary SSH host by its first delivery pass (R-HK5RP), after a take-over by R-VFXDK, and as the local host by
R-VFXDK's removals.

Forgetting a container host sends nothing to it, so its containers keep the credentials delivered to them. A user who
does not trust whoever holds that machine revokes them with the vendor. The same holds for a sandbox forgotten without a
confirmed deletion (R-ZSN74).

enforced_by: review

### R-NKVFJ: A failed launch-credential lookup

Beyond R-JGYNP (the host keeps both agents' last delivered launch credentials and warns per affected agent): when either
agent's selected launch credential lookup fails, delivery leaves the combined file, both launch stamps and both legacy
settings files alone. It reports each failed lookup by agent and continues with the separate GitHub slot.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_leaves_github_available_and_reports_a_setup_notice

### R-RACCN: Host details keep earlier warnings

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::host_details_keep_both_file_failures,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::storage_failures_name_each_file,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_github_upload_preserves_the_launch_result,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_launch_write_keeps_the_cleanup_warning

### R-6X9Q3: Warnings are ordered by attempt

enforced_by: review

### R-B3HPR: Warnings reach the host feed

Beyond R-JP9V3 (a failed delivery turns the host's status and mark amber with a bounded, control-escaped, secret-free
reason, unless a blocking red phase keeps its own): warning changes invalidate the host feed and project through host
details independently of connection phase. Rail color and the attention list follow them only where nothing outranks
them: a blocking (red) host phase keeps its color (R-X5SGW), and a row that outranks a problem keeps the host's
attention row: an SSH sign-in row (R-9ZQ3Y), live setup, Update or uninstall progress or an environment's working
**Deleting** row (R-2CZJV, R-JPHQX, R-EQYJ5), or a required protocol-skew Update (R-2CZJV, R-JPHQX).

enforced_by: review

### R-JS8RW: Settings failures never quote the file

Read commands carry no Farhelm-supplied secret bytes on stdin and never print file contents on stderr. Parse diagnostics
for ~/.claude.json, ~/.claude/settings.json and ~/.codex/config.toml may name the structural error kind and line/column
(computed from byte spans for TOML rather than rendering toml_edit source snippets) but must never quote raw file
contents or values.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/agent_endpoints.rs::incompatible_codex_documents_fail_without_echoing_contents,
test:/crates/farhelm-helm/src/provisioning/agent_endpoints.rs::malformed_settings_report_only_the_kind_and_location,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::backend_failures_leave_saved_values_and_safe_warnings

### R-GEKT5: GitHub token delivery sets up gh

The command is token-free. While an old temporary copy cannot be removed (R-42X20), the step is not reached, even though
the new token is already installed, so a failing cleanup does not rerun it at every connection. A missing gh completes
the slot without a warning (R-3241S). The slot is unknown from before the token file is sent (R-0FYHC) until this step
succeeds, so after a failure the next delivery sends the token file again, or removes it if no token is chosen by then.
Whether the step runs is decided from the stamp as it was before the send, so it can run once more on a host that had
completed it whenever that stamp was forgotten: after an interrupted delivery, a failed cleanup of temporary copies, a
take-over, an adoption or a schema step (R-FZTH7). Endpoint stamps committed earlier stay successful. On an ordinary SSH
host the GitHub slot installs or removes only the token file (R-2DMB9).

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_gh_setup_keeps_the_file_and_retries_only_the_unfinished_slot,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_setup_waits_for_copy_cleanup_on_install_and_rotation,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_expired_github_slot_preserves_the_helper_stamp,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::none_removes_a_token_whose_gh_setup_failed,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
review

### R-AE7P0: None leaves Git alone

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
review

### R-Q15H7: What authorizes the legacy cleanup

Beyond R-XM628 and R-3TB7V (an earlier Farhelm delivery's stamp authorizes one cleanup of Farhelm's old entries in the
agent's settings): before publishing the snapshot, a legacy stamp authorizes clearing the old Farhelm keys for that
agent. For Claude, any stamp other than Cleared counts (Absent or Endpoint, including stamps the schema 107 upgrade
rewrote from the removed Subscription mode). For Codex, only an Endpoint stamp records a settings write, and an old
Absent stamp leaves Codex settings alone.

Why: otherwise an old Claude settings URL can take precedence and receive the new token, and an old Codex settings
bearer can survive a provider override that omits a bearer.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_none_cleans_legacy_endpoint_once_without_touching_auth

### R-CN0ND: No legacy stamp, nothing to clean

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_modes_reconcile_without_touching_unstamped_settings

### R-5QXB1: A failed legacy cleanup

The host warning names the affected agent, and credential replacement reports the warning when that agent's selection
uses the replaced name.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_cleanup_failure_preserves_the_claude_slot,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_cleanup_keeps_its_agent_warning_and_skips_launch,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::failed_claude_cleanup_still_removes_a_retired_launch_token,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::failed_cleanups_after_a_take_over_still_remove_the_launch_file,
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_launch_write_keeps_the_cleanup_warning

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

If a symlink or non-regular file prevents seeding, warn at once. The immediate retry for concurrent edits (R-17FTZ)
applies to changed contents or a change in whether the file exists. Reconnection retries the seed and repeats the
warning if the destination still prevents seeding.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::linked_onboarding_warns_without_an_immediate_retry,
review

### R-2HNFA: Seed limits

Accepted gap: these leave the slot in the same pending state as R-VH8QE, and a concurrent Claude write between the
comparison and the replacement can be lost.

Why: the seed exists for fresh and disposable recipe hosts, and hosts with large files have already completed
onboarding.

enforced_by: review
