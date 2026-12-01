+++
kind = "area"
scope = "Named credentials catalog and delivery to recipe hosts: per-agent None/API endpoint/Subscription, GitHub token and gh helper, removal and failure reporting, credentials never reach the preparer, agent credentials stay on agent hosts"
+++

# Environment credentials

This part covers the named credential catalog in Settings → Credentials and how an environment recipe's credential
choices reach the hosts made from it. Recipes themselves, and when delivery runs and how it reports a late host, are in
the environments-recipes part; what each harness does with a delivered credential (Codex's endpoint provider and
auth.json, Claude's settings files) is in its harness part.

## Summary

**The catalog in Settings**

- R-8C32M: **Credentials** (lock icon) holds named GitHub tokens, agent subscription logins and API endpoint tokens in
  three lists showing name, recipe use and time.
- R-P2BMH: Credential names use the recipe-name grammar, are unique across all kinds, and cannot change after creation;
  nor can a saved credential's kind.
- R-RW2E7: Editing a credential opens in place with Back, Name, a write-only secret field, Delete, Cancel and Save.
- R-N95H3: The credential editor keeps its fields in one card and shows the session marks beside the agent login
  choices.
- R-C0211: Agent logins are Claude Code (a `claude setup-token` token) or Codex (an auth.json, validated only as a JSON
  object of at most 64 KiB).
- R-4G1V6: An empty credential replacement keeps the saved value, and Settings never returns a saved secret.
- R-87W6Z: A failed credential save keeps the draft and shows its reason; closing Settings counts the credential draft
  as unsaved.
- R-JTP60: A successful credential save with failed deliveries closes and clears the editor and shows the failures on
  the Credentials overview.
- R-CQFT2: Credential Delete is unavailable while a recipe uses it, naming the recipes; reference changes refresh an
  open editor without losing its unsaved text.
- R-YX7JW: Credentials includes the Tensorlake API key form (Save, Test, Clear), labelled **Tensorlake API key** there
  and **API key** in Tensorlake.
- R-Y6DQK: The Credentials overview and each credential editor show one prominent, danger-tinted **Not encrypted on
  disk** warning; the Tensorlake key form defers to it there.
- R-1TKV9: A Tensorlake key save or clear in either form updates both forms' saved-key metadata at once; each keeps its
  own draft; the stored key is not duplicated.

**Choosing credentials in a recipe**

- R-4GJDX: Each agent's recipe credential choice is None, API endpoint (base URL plus optional named endpoint token) or
  Subscription (a named login for that agent).
- R-R7KJH: Switching a recipe agent's credential mode keeps each mode's draft but saves only the selected choice.
- R-CZ971: Recipes select credentials by name; setup, connection and replacement delivery resolve the current saved
  values.
- R-15CW7: A recipe's GitHub block selects None or a GitHub-token name from Settings → Credentials.
- R-WFWGH: A gateway that needs extra headers belongs under None, with the image providing its complete credentials.

**Delivery to hosts**

- R-MQEMM: Farhelm keeps launch credential variables in a private file in the host's supervisor state directory and
  reads it for every new process it starts, including terminal tabs and Restart.
- R-GGTZ5: Credential changes do not alter running processes; they keep the environment they started with.
- R-D20J7: Choosing None for an agent removes that agent's Farhelm-managed entries from the private state file.
- R-JGYNP: If Farhelm cannot read Claude's or Codex's recipe credential, the host keeps both agents' last delivered
  launch credentials and warns per affected agent.
- R-865TB: Farhelm atomically replaces one private GitHub token file in the host's supervisor state directory; the
  supervisor reads it afresh at every agent spawn, tab spawn and Restart and injects `GH_TOKEN`.
- R-YR3Z7: The GitHub token is never persisted in a session launch or passed on a command line.
- R-GNY02: GitHub None removes only Farhelm's own token file; host environment and manually configured Git
  authentication stay untouched.
- R-JEW0T: Existing processes keep their environment when the GitHub token changes; older supervisors ignore the token
  file and need setup or Update.
- R-KD6JX: Farhelm-built snapshots include Ubuntu's gh package.
- R-2DMB9: The first GitHub-token delivery configures gh's global Git credential helper for github.com without passing
  the token to that command.
- R-3241S: Hosts without gh (older images or snapshots) still get the token file and stay usable, with a host-details
  warning that private clones need gh; the next connection retries.

**Removing a credential**

- R-42X20: Removing a credential from Farhelm is best effort: connected hosts reconcile Farhelm-managed credential files
  at their next connection.
- R-AMAJ9: Vendor-owned login files, including a delivered Codex login, follow the vendor's own sign-out rules, not
  Farhelm's removal (known gap).
- R-76Y51: A leaked credential must still be revoked with the vendor even after removing it from Farhelm.

**Where credentials live and who owns them**

- R-F1MV9: Agent credentials normally live on the host running the agent, in the agent's own standard configuration
  (exception: R-52Y2H).
- R-52Y2H: The helm stores Settings credential-catalog entries unencrypted, never returns them, and sends selected
  values only to the environment recipe hosts that use them.
- R-4Z3DG: Farhelm never reads credentials out of any agent configuration, proxies them, logs them or passes them as
  command-line arguments.
- R-8SJ0X: When Farhelm supplies an agent's credentials, credentials for that agent already in the image or host
  configuration give undefined results (known gap).
- R-T0N58: Credentials in image and user settings belong to the image or user: an unstamped Codex bearer, custom headers
  and helpers stay in place.
- R-JABXZ: Farhelm delivers none of its agent logins, endpoint credentials, GitHub tokens, gh Git configuration or
  tunnels to the snapshot preparer; they are applied per host.
- R-DADGY: A custom base's existing authentication is preserved and may be inherited by hosts for agents whose recipe
  choice is None; the base author is responsible (accepted).

## Rules

### R-8C32M: The Credentials section

**Credentials**, with a lock icon, holds named GitHub tokens, agent subscription logins and API endpoint tokens in three
lists. Each list shows the name, recipe use and saved or replaced time.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::credentials_reads_its_catalog_whenever_shown_and_lists_each_entry_in_its_kinds_list,
review

### R-P2BMH: Credential names and kinds

Names use the recipe-name grammar, are unique across all kinds, and cannot be changed after creation; neither can the
kind of a saved credential.

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::the_editor_checks_the_name_and_the_secret_before_sending,
review

### R-RW2E7: The credential editor

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::back_and_cancel_discard_the_draft_without_asking, review

### R-N95H3: The credential editor's card

enforced_by: review

### R-C0211: Agent logins

The agent-login editor selects Claude Code or Codex. Claude accepts the token from `claude setup-token`. Codex accepts a
pasted or selected auth.json, validated only as a JSON object of at most 64 KiB. A selected file is shown by name and
validation status, with Clear to return to the empty paste box. Pasted text stays visible for editing.

enforced_by:
test:crates/farhelm-helm/src/credentials_tests.rs::codex_accepts_opaque_objects_and_revision_overflow_is_safe,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_chosen_codex_login_is_hidden_and_saved_only_on_submit,
review

### R-4G1V6: Secrets are write-only

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::replacement_keeps_identity_and_blank_keeps_revision,
test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes

### R-87W6Z: A failed save and closing Settings

A failed save keeps the draft and shows its reason. Closing Settings includes the credential draft in the
unsaved-changes question.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_refused_save_keeps_the_draft_with_the_helms_words,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::two_drafts_on_credentials_show_that_page_behind_the_close_question

### R-JTP60: A save whose deliveries failed

A successful save with failed deliveries closes and clears the secret editor, and shows the delivery failures on the
Credentials overview.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach

### R-CQFT2: Delete while a recipe uses a credential

Delete is unavailable while a recipe uses a credential, with the recipe names shown. Reference changes refresh an open
credential editor without discarding its unsaved replacement text.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::delete_is_unavailable_while_a_recipe_uses_the_credential,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::an_open_editor_follows_a_fresh_read_and_keeps_its_secret

### R-YX7JW: The Tensorlake API key in Credentials

Credentials includes the same Tensorlake API key form as the Tensorlake section.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::the_tensorlake_key_saves_tests_and_clears_with_write_only_metadata

### R-Y6DQK: The storage warning

Each warning explains that anyone who can read the helm's state directory can read the values. The overview's warning
names the Tensorlake API key, so the key form there shows none of its own; in the Tensorlake section the key form shows
its own warning, worded for that one key.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::the_overview_and_the_editor_each_show_one_storage_warning

### R-1TKV9: Two forms, one Tensorlake key

Credentials does not rename or duplicate the stored Tensorlake key.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs::a_save_in_either_key_form_shows_in_both_and_each_keeps_its_own_typed_key

### R-4GJDX: An agent's credential choice

Each agent's recipe choice is one of **None | API endpoint | Subscription**. API endpoint requires a base URL and offers
named endpoint tokens. Subscription requires a named login for that agent, taken from Credentials. Switching between the
modes is R-R7KJH.

enforced_by:
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::codex_subscription_and_endpoint_are_exclusive_named_choices,
test:crates/farhelm-proto/src/tensorlake/recipes_tests.rs::claude_subscription_is_an_exclusive_named_choice,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::each_picker_offers_its_kind_and_save_sends_the_names_chosen

### R-R7KJH: Switching modes keeps each draft

In the recipe editor, switching between None, API endpoint and Subscription retains each mode's draft (the endpoint and
login drafts stay separate), but saving persists only the currently selected choice.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::switching_an_agents_mode_keeps_each_modes_draft,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::claude_modes_keep_drafts_and_submit_only_the_selected_credentials

### R-CZ971: Recipes refer to credentials by name

Recipes select API endpoint tokens, GitHub tokens and Claude or Codex subscription logins by name; setup, connection and
replacement delivery resolve the current saved values.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/recipes_tests.rs::endpoint_references_survive_url_changes_and_track_replacements,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
review

### R-15CW7: The recipe's GitHub block

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::the_github_token_choice_saves_back_and_none_sends_no_name

### R-WFWGH: Gateways that need extra headers

A gateway needing extra headers belongs under the None credential mode, with the image providing its complete
credentials.

enforced_by: review

### R-MQEMM: Launch credentials are read for each new process

Farhelm stores the launch credential variables in a private file in the host's supervisor state directory. It reads that
file for each new process it starts, including terminal tabs and Restart.

enforced_by: test:crates/farhelm-supervisor/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
review

### R-GGTZ5: Running processes keep their environment

A change to a recipe's credentials affects only processes started afterwards.

enforced_by: review

### R-D20J7: None removes the agent's managed entries

enforced_by: review

### R-JGYNP: An unreadable recipe credential

If Farhelm cannot read either Claude's or Codex's recipe credential, the host keeps both agents' last delivered launch
credentials. The host warning names each affected agent, and a replacement for those launch credentials reports that
delivery failed. Separate Codex login and GitHub token updates can still reach the host.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_allows_codex_login_rotation_and_reports_a_setup_notice

### R-865TB: The GitHub token file

The matching supervisor reads the file afresh at every host-terminal agent spawn, terminal-tab spawn and Restart
relaunch, injecting `GH_TOKEN` before the login shell, so managed checkout clones see it too.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::managed_github_token_is_fresh_for_agents_tabs_and_restart,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token,
test:crates/farhelm-supervisor/src/github_token.rs::each_injection_reads_the_current_file_and_preserves_unmanaged_environment

### R-YR3Z7: The GitHub token stays out of launches and command lines

The token is never persisted in a session launch record and never passed on a command line.

enforced_by: review

### R-GNY02: GitHub None removes only Farhelm's file

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
review

### R-JEW0T: Token changes and older supervisors

Existing processes keep their environment when the GitHub token selection or value changes. Older supervisors ignore the
token file and need setup or Update before the token takes effect.

enforced_by: review

### R-KD6JX: Snapshots include gh

enforced_by: review

### R-2DMB9: gh as Git's credential helper

The first GitHub-token delivery to a host configures gh's own global Git credential helper for github.com, without
supplying a token to that configuring command.

enforced_by: review

### R-3241S: Hosts without gh

Hosts created from reused images before recipes always built snapshots, and hosts using older snapshots, need `gh`
installed for private HTTPS clones. If `gh` is missing, the token file is still installed, the connection remains
usable, and host details warn that private clones need gh. The next connection or credential replacement retries the gh
configuration.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_without_gh_keeps_the_file_and_retries_only_the_unfinished_slot

### R-42X20: Removal is best effort

Removing a credential from Farhelm is best effort at the next opportunity. An already connected host reconciles
Farhelm-managed credential files at its next connection, subject to the delivery rules of the environments-recipes part.

enforced_by: review

### R-AMAJ9: Vendor-owned login files

Removing the credential from Farhelm does not necessarily remove a vendor-owned login file; it follows the vendor's own
sign-out rules. A delivered Codex login is one example.

enforced_by: review

### R-76Y51: Revoke leaked credentials with the vendor

Removal from Farhelm is best effort (R-42X20).

enforced_by: review

### R-F1MV9: Agent credentials stay on the agent's host

The Settings credential catalog (R-52Y2H) is the explicit exception.

enforced_by: review

### R-52Y2H: The credential catalog

The Settings credential catalog is an explicit exception to R-F1MV9: the helm stores logins and tokens the user enters
there, unencrypted, and never returns their saved values. For environment recipes it sends selected values only to those
hosts, into their usual configuration or Farhelm's own state there.

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
review

### R-4Z3DG: What Farhelm never does with credentials

Farhelm never reads credentials out of any machine's agent configuration, never proxies them, never logs them, and never
passes them as command-line arguments.

enforced_by: review

### R-8SJ0X: Two owners for one agent's credentials

For each agent, credentials belong either to Farhelm (API endpoint or Subscription) or to the base image and host
(None). When Farhelm supplies credentials, credentials for that agent already present in the image or host configuration
give undefined results; Farhelm does not reconcile the two.

enforced_by: review

### R-T0N58: Image and user settings keep their credentials

Beyond R-QRTWV (the Codex endpoint bearer Farhelm delivers) and R-XM628 (the one stamped cleanup of Codex's settings):
the ownership rule of R-8SJ0X applies to image and user settings. A bearer in an unstamped Codex configuration stays the
image's or user's. Custom headers and helpers also remain in place.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::tokenless_codex_waits_for_hello_and_keeps_unstamped_settings,
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::codex_cleanup_keeps_provider_tables_and_unrelated_settings

### R-JABXZ: Nothing reaches the preparer

Farhelm delivers none of its own agent logins, endpoint credentials, GitHub tokens, gh Git configuration or tunnels to
the preparer sandbox: preparation invokes no credential delivery or gh setup and creates no tunnels. Credentials and
tunnels selected in Farhelm stay per-host connection and setup work, applied separately to each host and never baked
into the prepared snapshot.

enforced_by: review

### R-DADGY: A custom base's own authentication

A custom base's existing authentication is preserved in the prepared snapshot and may be inherited by hosts created from
it, for agents whose recipe choice is None. This is accepted because the base's author is responsible for that content;
prepared snapshots are not promised to be free of inherited credentials.

enforced_by: review
