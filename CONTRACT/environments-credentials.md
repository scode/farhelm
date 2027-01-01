+++
kind = "area"
scope = "Named credentials catalog and delivery to recipe hosts and ordinary SSH hosts: per-agent None/API endpoint, GitHub token and gh helper, removal and failure reporting, credentials never reach the preparer, agent credentials stay on agent hosts"
+++

# Environment credentials

This part covers the named credential catalog in Settings → Credentials and how credential choices reach hosts: an
environment recipe's choices reach the hosts made from it, and an ordinary SSH host's own choices reach that host.
Recipes themselves, and when delivery to recipe hosts runs and how it reports a late host, are in the
environments-recipes part; what each harness does with a delivered credential (Codex's endpoint provider, Claude's
settings files) is in its harness part. Farhelm does not store or ship agent vendor OAuth or consumer subscription
credentials (R-RCF9H in the global part); the only agent credentials it supplies are API endpoints.

## Summary

**The catalog in Settings**

- R-8C32M: **Credentials** (lock icon) holds named GitHub tokens and API endpoint tokens in two lists showing name,
  recipe and host use, and time.
- R-P2BMH: Credential names use the recipe-name grammar, are unique across all kinds, and cannot change after creation;
  nor can a saved credential's kind.
- R-RW2E7: Editing a credential opens in place with Back, Name, a write-only secret field, Delete, Cancel and Save.
  Delete always asks in place, starting on Cancel, whether or not session confirmations are skipped.
- R-N95H3: The credential editor keeps its fields in one card.
- R-4G1V6: An empty replacement in the helm API keeps the saved value without attempting delivery. Settings disables
  Save for empty or whitespace-only replacements and refuses whitespace-only text on closing Save. Settings never
  returns a saved secret except in an explicit opt-in configuration export with credentials included.
- R-87W6Z: A failed credential save keeps the draft and shows its reason; closing Settings counts the credential draft
  as unsaved.
- R-JTP60: A successful credential save that missed hosts closes and clears the editor. Name the credential in the
  compact warning pinned above the scrolling Credentials overview and in each host's line. Make every host and reason
  reachable by keyboard and pointer. Explain both ways to retry. Within one Settings opening and configuration
  (R-YBFYG), keep the report until that credential is replaced without failures or deleted, or another save reports
  missed hosts. Until the uncovered overview shows the report outside Search, with no page or closing Save running and
  no close waiting for work, mark Credentials in the sidebar, point to it during Search without moving focus and show it
  once before closing (R-NS0X3, R-MBG7X). After ordinary Save, return focus to the previous control or edited row if the
  user waited.
- R-CQFT2: Credential Delete is unavailable while a recipe or ordinary SSH host uses it, naming the recipes and hosts;
  reference changes refresh an open editor without losing its unsaved text.
- R-YX7JW: Credentials includes the Tensorlake API key form (Save, Test, Clear), labelled **Tensorlake API key** there
  and **API key** in Tensorlake.
- R-Y6DQK: The Credentials overview and each credential editor show one prominent, danger-tinted **Not encrypted on
  disk** warning; the Tensorlake key form defers to it there.
- R-1TKV9: A Tensorlake key save or clear in either form updates both forms' saved-key metadata at once; each keeps its
  own draft; the stored key is not duplicated.

**Choosing credentials in a recipe**

- R-4GJDX: Each agent's recipe credential choice is None or API endpoint (base URL plus optional named endpoint token).
  A Codex endpoint is for terminal Codex and prevents a Codex (Farhelm) launch (R-JQ5EK).
- R-R7KJH: Switching a recipe agent's credential mode keeps the endpoint draft but saves only the selected choice.
- R-CZ971: Recipes and ordinary SSH hosts select credentials by name; setup, connection, host-save and replacement
  delivery resolve the current saved values.
- R-15CW7: A recipe's GitHub block selects None or a GitHub-token name from Settings → Credentials.
- R-WFWGH: A gateway that needs extra headers belongs under None, with the image providing its complete credentials.

**Choosing credentials for an ordinary SSH host**

- R-WTKZZ: Ordinary SSH hosts (not local or recipe-backed hosts) offer a Host settings Credentials section (GitHub token
  and Claude/Codex None or API endpoint) with explicit Save, 20 s supervisor push, private-state-only delivery, and
  nonfatal delivery warnings in Host details and Host settings → Credentials (connected-only **Retry** advice, no
  separate resend button, rail and attention list per R-B3HPR, exceptions in R-VJ0D4). The same Codex restriction
  applies as in recipes (R-4GJDX).

**Delivery to hosts**

- R-MQEMM: Farhelm keeps launch credential variables in a private file in the host's supervisor state directory and
  reads it for every new process it starts, including terminal tabs and Restart. Never pass
  `FARHELM_CODEX_ENDPOINT_TOKEN` to Codex (Farhelm) (R-JQ5EK).
- R-GGTZ5: Credential changes do not alter running processes; they keep the environment they started with.
- R-D20J7: Choosing None for an agent removes that agent's Farhelm-managed entries from the private state file.
- R-JGYNP: If Farhelm cannot read Claude's or Codex's selected credential (from a recipe or an ordinary SSH host), the
  host keeps both agents' last delivered launch credentials and warns per affected agent.
- R-E9X79: A failure to deliver or remove Claude's or Codex's API credentials doesn't stop Farhelm from updating or
  removing the GitHub token on the same host in the same attempt, or the other way round, unless the whole attempt or
  its connection ended (cases in detail). Each success is remembered on its own, and the host's warning gives both
  reasons when both fail.
- R-865TB: Farhelm atomically replaces one private GitHub token file in the host's supervisor state directory; the
  supervisor reads it afresh at every agent spawn, tab spawn and Restart and injects `GH_TOKEN`.
- R-AJ5AV: While a GitHub token is chosen for a host, Git in the sessions, terminal tabs and checkouts Farhelm starts
  there uses it for `https://github.com` instead of the user's own credential helpers. Farhelm does this through those
  processes' environment, not a Git configuration file (recipe hosts' separate gh setup is R-2DMB9), and keeps Git from
  handing the token to those helpers to save. Logins that need no helper, helpers added with `git -c`, and supervisors
  not yet updated, are in detail.
- R-YR3Z7: The GitHub token is never persisted in a session launch or passed on a command line.
- R-GNY02: GitHub None removes only Farhelm's own token file and Farhelm's temporary copies of it; host environment and
  manually configured Git authentication stay untouched.
- R-JEW0T: Existing processes keep their environment when the GitHub token changes; older supervisors ignore the token
  file, or pass it on only as `GH_TOKEN` without R-AJ5AV's Git settings, and need setup or Update.
- R-KD6JX: Farhelm-built snapshots include Ubuntu's gh package.
- R-2DMB9: On an environment recipe host with gh installed, a GitHub-token delivery also configures gh's global Git
  credential helper for github.com, unless Farhelm's record shows a token already delivered there, without passing the
  token to that command; an ordinary SSH host gets only the token file, and Farhelm never runs that gh setup there.
- R-3241S: Environment recipe hosts without gh (older images or snapshots) get the token file, and private clones work
  there without gh once the host is updated (R-AJ5AV); a missing gh is not a warning.

**Removing a credential**

- R-42X20: Removing a credential from Farhelm is best effort: clearing it in a connected ordinary SSH host's settings
  pushes the removal within 20 s, while recipe edits and disconnected hosts reconcile Farhelm-managed credential files
  at their next connection. Delivering or removing a credential also clears copies an interrupted delivery left; a copy
  that cannot be removed counts as a failure and is tried again at a later connection. After the updates that added
  these checks, each sandbox, container and ordinary SSH host is checked once. Containers dropped by **Forget this
  host** (R-S6JK2) keep theirs, and may never be reconciled (accepted). A sandbox forgotten without a confirmed deletion
  (R-ZSN74) keeps its files too if it still exists.
- R-QXX9C: Taking over this machine's local host, where Farhelm delivers no credentials, removes the GitHub token and
  API endpoint files another Farhelm delivered there, so sessions started there afterwards no longer get them. It is
  best effort and tried again at each connection until both removals are confirmed, also after Farhelm restarts. Local
  failures are logged only. Before Take over, warn that Farhelm will try to remove both files and they may be the last
  copies.
- R-76Y51: A leaked credential must still be revoked with the vendor even after removing it from Farhelm.
- R-VRQS8: Upgrading drops saved Claude and Codex logins, strips them from recipes (to None, snapshots unchanged), and
  on next connect refreshes recipe hosts that may still hold a Farhelm-managed Claude token; Codex logins are left alone
  (lookup deferral and cleanup retries in detail).

**Where credentials live and who owns them**

- R-F1MV9: Agent credentials normally live on the host running the agent, in the agent's own standard configuration
  (exception: R-52Y2H).
- R-52Y2H: The helm stores Settings credential-catalog entries unencrypted, never returns them except in an explicit
  opt-in configuration export, and sends selected values only to the environment recipe hosts and ordinary SSH hosts
  that use them (into Farhelm's own state there).
- R-4Z3DG: Farhelm never reads credentials out of any agent configuration, proxies them, logs them or passes them as
  command-line arguments.
- R-8SJ0X: On Claude Code and Claude (Farhelm) launches and restarts with a delivered API endpoint, Farhelm sets the
  base URL and token from the same selection after login shell startup, immediately before launching the configured
  command. This assumes startup preserves Farhelm's private variables (R-H0FBP). If startup clears the handoff, warn and
  launch without `ANTHROPIC_AUTH_TOKEN`. Host settings and the recipe editor warn that Claude Code's own settings can
  still interfere. Allow launch and leave manual terminal commands alone. Other conflicts with image or host credentials
  remain undefined.
- R-T0N58: Credentials in image and user settings belong to the image or user: an unstamped Codex bearer, custom headers
  and helpers stay in place.
- R-JABXZ: Farhelm delivers none of its endpoint credentials, GitHub tokens, gh Git configuration or tunnels to the
  snapshot preparer; they are applied per host.
- R-DADGY: A custom base's existing authentication is the base author's content outside R-RCF9H: Farhelm preserves it
  without inspecting or stripping it, and hosts for agents set to None may inherit it (accepted).

## Rules

### R-8C32M: The Credentials section

**Credentials**, with a lock icon, holds named GitHub tokens and API endpoint tokens in two lists. Each list shows the
name, the recipes and ordinary SSH hosts that use it, and the saved or replaced time. Host names are shown as host text.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::credentials_reads_its_catalog_whenever_shown_and_lists_each_entry_in_its_kinds_list,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::ssh_hosts_that_use_a_credential_are_named_as_host_text_and_hold_its_delete,
review

### R-P2BMH: Credential names and kinds

Names use the recipe-name grammar, are unique across all kinds, and cannot be changed after creation; neither can the
kind of a saved credential.

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::the_editor_checks_the_name_and_the_secret_before_sending,
review

### R-RW2E7: The credential editor

Why: Farhelm never shows the secret again, and Delete sits beside Cancel and Save.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::deleting_a_credential_asks_first_even_with_confirmations_skipped,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_credential_delete_confirmed_after_a_recipe_began_using_it_sends_nothing,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::back_and_cancel_discard_the_draft_without_asking, review

### R-N95H3: The credential editor's card

enforced_by: review

### R-4G1V6: Secrets are write-only

The helm makes no delivery attempt for an empty replacement. To avoid making that look like a successful retry, the
editor asks for a new token and never sends a blank replacement. If the user typed only whitespace and chooses Save when
closing Settings, keep the draft and show "a credential value is required" (R-87W6Z).

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::replacement_keeps_identity_and_blank_keeps_revision,
test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::blank_replacements_disable_save_and_whitespace_blocks_close

### R-87W6Z: A failed save and closing Settings

A failed save keeps the draft and shows its reason. Closing Settings includes the credential draft in the
unsaved-changes question.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_refused_save_keeps_the_draft_with_the_helms_words,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::two_drafts_on_credentials_show_that_page_behind_the_close_question

### R-JTP60: A save whose deliveries failed

The Credentials overview reports what happened during that save (R-GS2BM). Explain that the user can replace the
credential again or choose **Retry** from the affected host's menu in the main window's **Hosts** panel. Reconnecting
can change the host's warning (R-JP9V3) without changing the report in Settings.

Keep one report in the open Settings dialog. Back, Cancel and adding a credential leave it intact. Deleting a credential
or replacing it without delivery failures clears the report only if it names that credential. Any replacement that
misses hosts supersedes the whole report, even for a different credential.

Each new report starts unseen. Drawing the overview with no editor or dialog covering it, outside Search and while no
page or closing Save is running and no close is waiting for work, clears only the unseen mark. Clearing the report or
importing a configuration (R-YBFYG) clears the mark with it.

Returning focus can scroll a long list past every failure. Keep the warning in view while the list scrolls. For ordinary
Save, follow R-DK175 and R-V4P1S. When Settings is closing, keep the missed-host lines in view if the user waited
(R-MBG7X).

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::ordinary_missed_delivery_returns_to_edit_with_a_visible_warning,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::only_resolving_the_reported_credential_clears_its_warning,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::search_points_to_an_unseen_delivery,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::resolving_a_hidden_report_retires_the_delivery_mark,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::replacing_configuration_retires_unseen_delivery,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::cancelling_another_edit_preserves_the_delivery_report_during_a_closing_save

### R-CQFT2: Delete while a recipe or host uses a credential

Delete is unavailable while a recipe or ordinary SSH host uses a credential, with the recipe and host names shown.
Reference changes refresh an open credential editor without discarding its unsaved replacement text.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::delete_is_unavailable_while_a_recipe_uses_the_credential,
test:crates/gui/farhelm-gui/src/settings/credential_tests.rs::ssh_hosts_that_use_a_credential_are_named_as_host_text_and_hold_its_delete,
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

Each agent's recipe choice is one of **None | API endpoint**. API endpoint requires a base URL and offers named endpoint
tokens. Switching between the modes is R-R7KJH.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::each_picker_offers_its_kind_and_save_sends_the_names_chosen,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::codex_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice

### R-R7KJH: Switching modes keeps the endpoint draft

In the recipe editor, switching between None and API endpoint retains the endpoint draft, but saving persists only the
currently selected choice.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::switching_an_agents_mode_keeps_the_endpoint_draft,
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::claude_modes_keep_the_endpoint_draft_and_submit_only_the_selected_choice

### R-CZ971: Recipes and hosts refer to credentials by name

Recipes and ordinary SSH hosts select API endpoint tokens and GitHub tokens by name; setup, connection, a host's
credentials save and replacement delivery resolve the current saved values.

enforced_by:
test:crates/farhelm-helm/src/environment/recipes_tests.rs::endpoint_references_survive_url_changes_and_track_replacements,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
review

### R-15CW7: The recipe's GitHub block

enforced_by:
test:crates/gui/farhelm-gui/src/settings/recipes/draft_tests.rs::the_github_token_choice_saves_back_and_none_sends_no_name

### R-WFWGH: Gateways that need extra headers

enforced_by: review

### R-WTKZZ: An ordinary SSH host's Credentials section

The section is offered on ordinary SSH hosts only; its place in Host settings is R-G8CKR's. Its GitHub token picker
offers None and the named GitHub tokens; Claude Code and Codex each choose None or API endpoint, with a base URL and an
optional named endpoint token, as a recipe's agents do (R-4GJDX, R-R7KJH). Its Save sends the whole selection; how the
dialog treats a save that is out, or unsaved choices, is R-0GZCQ's and R-DBKX9's. A connected host receives the change
within 20 s over the supervisor protocol; a disconnected one at its next connection (R-CZ971). Delivery writes
private-state files only (no `~/.claude.json` onboarding seed or vendor-config edits). A failed delivery is a warning
beside a successful save, shown in Host details, in Host settings → Credentials (R-VJ0D4), on the rail avatar and as
**Credentials not delivered** in the attention list unless a row that outranks it takes the host (R-B3HPR).

Host settings shows the standing **Credentials not delivered** warning as escaped host text. While connected, Host
details (R-JP9V3) and both the standing warning and a save's delivery warning in Host settings point to **Retry** in the
host's menu in the main window's Hosts panel to reconnect and retry delivery. Host settings stops giving that advice if
the installation identity changes. There is no separate resend button.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::each_kind_decides_its_own_offers,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::save_credentials_sends_the_selection_and_holds_the_dialog_while_out,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_done_save_says_whether_the_host_received_it,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::credential_warnings_follow_the_host_and_keep_the_save_result,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::untouched_choices_follow_pushes_and_touched_ones_stay,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::an_ssh_hosts_top_level_credential_warning_is_said_and_turns_it_amber,
test:crates/gui/farhelm-gui/src/session_list/attention/tests.rs::an_ssh_hosts_undelivered_credentials_are_a_problem_row,
review

### R-MQEMM: Launch credentials are read for each new process

Farhelm stores the launch credential variables in a private file in the host's supervisor state directory. It reads that
file for each new process it starts, including terminal tabs and Restart.

enforced_by: test:crates/farhelm-common/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
review

### R-GGTZ5: Running processes keep their environment

A change to a recipe's or an ordinary SSH host's credentials affects only processes started afterwards.

enforced_by: review

### R-D20J7: None removes the agent's managed entries

enforced_by: review

### R-JGYNP: An unreadable selected credential

If Farhelm cannot read either Claude's or Codex's selected credential, whether a recipe or an ordinary SSH host selects
it, the host keeps both agents' last delivered launch credentials. The host warning names each affected agent, and a
replacement for those launch credentials reports that delivery failed. Separate GitHub token updates can still reach the
host.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_lookup_failure_leaves_github_available_and_reports_a_setup_notice

### R-E9X79: API credentials and the GitHub token fail separately

This holds on sandboxes, containers and ordinary SSH hosts, whatever failed: a credential Farhelm cannot read, a failed
cleanup of old settings, a failed write, a temporary copy that cannot be removed, a full disk or a step that stalls. A
GitHub failure never undoes API credentials already delivered. The attempt ends for both when it fails before either is
tried, when the host is gone from Farhelm, when its overall time runs out, or when its connection ends or is replaced by
a newer one (R-0FYHC). Whatever was not delivered is tried again at a later connection or replacement (R-JP9V3).

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_succeeds_despite_a_failed_launch_write,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_launch_copy_left_behind_does_not_prevent_github_removal,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_refused_launch_does_not_prevent_github_removal_on_ssh,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::an_unanswered_launch_still_allows_github_removal_on_ssh,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_launch_record_write_leaves_no_codex_stamp_after_github,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::host_details_keep_both_file_failures,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_replaced_answer_on_an_older_lease_leaves_the_slot_to_the_newer_one,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_github_save_reports_a_pass_stopped_by_replaced,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_launch_upload_leaves_time_for_github,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_stalled_github_upload_preserves_the_launch_result

### R-865TB: The GitHub token file

The matching supervisor reads the file afresh at every host-terminal agent spawn, terminal-tab spawn and Restart
relaunch, injecting `GH_TOKEN` before the login shell, so managed checkout clones see it too. The same processes' Git
uses it for github.com (R-AJ5AV), whether or not gh is installed.

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::managed_github_token_is_fresh_for_agents_tabs_and_restart,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token,
test:crates/farhelm-common/src/github_token.rs::each_injection_reads_the_current_file_and_preserves_unmanaged_environment

### R-AJ5AV: Git uses the chosen GitHub token

Every process Farhelm gives its managed `GH_TOKEN` (R-865TB), a directly integrated agent's and a background checkout
build's included, also gets Git settings in its environment. They make the process's own `GH_TOKEN` the only answer a
credential helper gives for `https://github.com`. The settings hold no token. Git's other configuration keeps working,
including helpers for other hosts, `gist.github.com` and GitHub Enterprise servers. The user's logins outside Farhelm
are unaffected. Where the host has no token file, Farhelm adds nothing; a removed choice lasts there as long as R-42X20
says. A startup file that sets another `GH_TOKEN` decides what Git uses, as it does for `gh`.

Accepted gaps: a login Git uses without asking a helper still comes first (in the remote's URL, `~/.netrc` or
`http.extraHeader`), and a remote the user's Git rewrites to SSH does not use the token. A process that drops the
settings, or a tool that resets Git's helper list itself, gets Git's behavior without them. A helper that a tool adds
with `git -c` runs after Farhelm's: Git still uses the token, and hands it to that helper to save after a successful
use. A process that keeps the settings but loses `GH_TOKEN` gets nothing from a helper for github.com, even where the
user's own helper has a login. A supervisor from before this rule adds only `GH_TOKEN` (R-JEW0T).

enforced_by:
test:crates/farhelm-common/src/github_token.rs::git_uses_the_managed_token_for_github_and_the_users_helpers_elsewhere,
test:crates/farhelm-common/src/github_token.rs::inherited_git_settings_still_apply,
test:crates/farhelm-common/src/github_token.rs::git_follows_the_tokens_later_changes_in_the_child,
test:crates/farhelm-common/src/github_token.rs::each_injection_reads_the_current_file_and_preserves_unmanaged_environment,
test:crates/farhelm/tests/e2e/host_creates.rs::managed_github_token_is_fresh_for_agents_tabs_and_restart,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token, review

### R-YR3Z7: The GitHub token stays out of launches and command lines

The token is never persisted in a session launch record and never passed on a command line.

enforced_by: review

### R-GNY02: GitHub None removes only Farhelm's file

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_removal_is_not_done_while_a_leftover_copy_stays,
review

### R-JEW0T: Token changes and older supervisors

Existing processes keep their environment when the GitHub token selection or value changes. Supervisors from before the
token file ignore it and need setup or Update before the token takes effect. A supervisor from before R-AJ5AV injects
only `GH_TOKEN`, so Git there behaves as it did until Update. On an environment recipe host without gh, private HTTPS
clones then fail until Update, with no host-details warning (accepted).

enforced_by: review

### R-KD6JX: Snapshots include gh

enforced_by: review

### R-2DMB9: gh as Git's credential helper

A GitHub-token delivery to an environment recipe host that has gh, and where Farhelm has no record of a delivered token,
configures gh's own global Git credential helper for github.com, without supplying a token to that configuring command.
So it can run once more on such a host whenever Farhelm no longer knows that it completed, for example after an
interrupted delivery or a take-over, and at the one-time check of R-42X20. This is in addition to R-AJ5AV, for programs
that read only Git's configuration files. An ordinary SSH host receives only the token file (R-865TB): Farhelm never
runs `gh auth setup-git` there, so the user's own Git configuration files stay as they are, and Git uses the token
through R-AJ5AV alone.

enforced_by: review

### R-3241S: Hosts without gh

Hosts created from reused images before recipes always built snapshots, and hosts using older snapshots, can lack `gh`.
Delivery then installs the token file, skips the gh configuration of R-2DMB9 and counts as complete. Installing gh later
does not by itself run that configuration. Ordinary SSH hosts get no gh configuration (R-2DMB9).

enforced_by: review

### R-42X20: Removal is best effort

Removing a credential from Farhelm is best effort at the next opportunity. Saving an ordinary SSH host's credentials
while it is connected pushes the change, a removal included, within 20 seconds; a push that fails is reported, and the
host reconciles at its next connection. After a recipe edit, an already connected host reconciles Farhelm-managed
credential files at its next connection, subject to the delivery rules of the environments-recipes part; so does an
ordinary SSH host that was disconnected when its credentials were saved. An ordinary SSH host that Farhelm no longer
reaches (removed, uninstalled, or the old machine after adopting a new identity) keeps the files Farhelm delivered in
its supervisor state directory until a helm connects that supervisor again (R-NJ35R, R-D9RM5).

Writing, replacing or removing a credential file also removes Farhelm's own temporary copies of that file. A removal
that cannot remove them has failed. A write or replacement still puts the new file in place, but counts as a failed
delivery: the host warns, a save reports it, and a later connection tries again (matching ordinary SSH hosts). On a
sandbox or container, gh's Git setup (R-2DMB9) waits until that cleanup succeeds. After the updates that added these
checks, each sandbox, container and ordinary SSH host is checked once, at its next connection: both files are written or
removed to match the current choices, and leftover copies of them are cleaned up, without running host setup or changing
personal Git or agent settings on an ordinary SSH host. A file or leftover copy that cannot be reconciled then is tried
again at a later connection (R-JP9V3, R-JGYNP). The check does not resume or start anything.

Forgetting a container host (R-S6JK2) sends nothing to it. Its containers keep the credentials Farhelm delivered, and
agents still running there keep using them until the container is deleted on that machine or the credentials are revoked
with the vendor. If the machine may be in someone else's hands, revoke them (R-76Y51).

Forgetting a sandbox that no saved key can confirm (R-ZSN74) leaves the credentials delivered to it in place if it still
exists. Delete it in the Tensorlake account, or revoke them with the vendor (R-76Y51).

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_removal_is_not_done_while_a_leftover_copy_stays,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_launch_copy_left_behind_does_not_prevent_github_removal,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_setup_waits_for_copy_cleanup_on_install_and_rotation,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_115_removes_credentials_an_earlier_release_left_behind_once,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_119_reconciles_both_ssh_files_once_and_retries_failed_cleanup,
test:crates/farhelm-helm/src/provisioning.rs::removing_temporary_copies_is_narrow_and_reports_failure, review

### R-QXX9C: Taking over the local host removes delivered credentials

A removal that fails or does not finish can leave the file in place until a later connection retries it. The helm logs
the failure. The local host has no credentials of its own for a delivery warning to describe. The Take over question
(R-T95MM) warns that Farhelm will try to remove both files and they could be the last copies.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::local_takeover_warns_about_best_effort_removal_and_defaults_to_cancel,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_prepared_local_take_over_removes_both_files_even_after_a_restart,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_failed_take_over_removal_retries_locally_without_a_warning,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::unanswered_local_removals_give_up_together_and_stay_due

### R-76Y51: Revoke leaked credentials with the vendor

Removal from Farhelm is best effort (R-42X20).

enforced_by: review

### R-VRQS8: Upgrading drops saved agent logins

Upgrading drops saved Claude and Codex login entries and strips them from recipes (switching those agents to None
without changing snapshots). On the next connection, refresh credentials once for recipe hosts that may still have a
Farhelm-managed Claude OAuth token, including hosts already upgraded and deliveries Farhelm did not record. The refresh
removes the old Claude token from Farhelm's launch credentials file (R-RCF9H). If either agent's lookup fails, removal
is deferred until the next successful connection and the shared file stays intact (R-JGYNP), so new sessions can still
get the token until the refresh succeeds.

Only a prior settings stamp authorizes cleanup of `~/.claude/settings.json` (R-3TB7V, R-9VSKP). A failure can leave the
token there. The host warning names Claude. Replacing a token the connection uses also retries cleanup (R-JP9V3).

Codex's `~/.codex/auth.json` stays until the user signs out in Codex. R-XM628 covers endpoint settings only.

enforced_by:
test:crates/farhelm-helm/src/credentials_tests.rs::schema_107_drops_subscription_logins_and_preserves_everything_else,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_107_upgrade_clears_subscription_delivery_on_next_connect,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::schema_109_clears_an_unrecorded_claude_login_once_lookup_recovers,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::endpoint_lookup_failures_preserve_the_shared_file_and_fail_dependent_pushes,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::failed_claude_cleanup_still_removes_a_retired_launch_token,
review

### R-F1MV9: Agent credentials stay on the agent's host

The Settings credential catalog (R-52Y2H) is the explicit exception.

enforced_by: review

### R-52Y2H: The credential catalog

The Settings credential catalog is an explicit exception to R-F1MV9: the helm stores tokens the user enters there,
unencrypted, and never returns their saved values except in an explicit opt-in configuration export. It sends selected
values only to the environment recipe hosts and ordinary SSH hosts that use them, into Farhelm's own state there.

enforced_by: test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes,
review

### R-4Z3DG: What Farhelm never does with credentials

Farhelm never reads credentials out of any machine's agent configuration, never proxies them, never logs them, and never
passes them as command-line arguments.

enforced_by: review

### R-8SJ0X: Two owners for one agent's credentials

For each agent, credentials belong either to Farhelm (API endpoint) or to the base image and host (None). For a managed
Claude Code launch or Restart with a delivered endpoint, Farhelm reapplies both `ANTHROPIC_BASE_URL` and
`ANTHROPIC_AUTH_TOKEN` after login shell startup, immediately before starting the configured command. Both come from the
same selection read for that launch (R-MQEMM, R-ZCNA5), including the placeholder for a tokenless endpoint. Otherwise a
startup file setting just the URL could redirect the selected token.

Claude (Farhelm) uses the same handoff on ordinary SSH hosts. The adapter inherits the pair and passes it on to Claude
Code. With None selected, Farhelm leaves the host's Claude configuration alone.

As elsewhere, Farhelm trusts the user's shell setup (R-H0FBP). If it clears the private handoff, Farhelm warns and
launches without `ANTHROPIC_AUTH_TOKEN` rather than pairing a surviving token with an unknown address. A wrapper or a
command's own Bash startup can still change the environment after the handoff (R-V1J5W).

Host settings and the recipe editor warn at the Claude Code endpoint choice that Claude Code's own settings can still
interfere. Delivery does not verify which server Claude Code uses. Farhelm allows the launch. It does not reapply the
pair to commands typed in a terminal tab, where shell startup files can still override either value. Other conflicts
with credentials for the same agent in the image or host configuration have undefined results.

enforced_by:
test:crates/farhelm/tests/e2e/host_creates.rs::claude_endpoint_survives_shell_startup_and_refreshes_on_restart,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::both_claude_launches_stage_only_a_selected_endpoint,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_claude_endpoint_warns_about_conflicting_settings,
test:crates/gui/farhelm-gui/src/settings/recipe_credential_tests.rs::the_recipe_warns_about_conflicting_claude_settings,
review

### R-T0N58: Image and user settings keep their credentials

Beyond R-QRTWV (the Codex endpoint bearer Farhelm delivers) and R-XM628 (the one stamped cleanup of Codex's settings):
the ownership rule of R-8SJ0X applies to image and user settings. A bearer in an unstamped Codex configuration stays the
image's or user's. Custom headers and helpers also remain in place.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::codex_absent_stamp_preserves_later_user_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::tokenless_codex_waits_for_hello_and_keeps_unstamped_settings,
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::codex_cleanup_keeps_provider_tables_and_unrelated_settings

### R-JABXZ: Nothing reaches the preparer

Farhelm delivers none of its own endpoint credentials, GitHub tokens, gh Git configuration or tunnels to the preparer
sandbox: preparation invokes no credential delivery or gh setup and creates no tunnels. Credentials and tunnels selected
in Farhelm stay per-host connection and setup work, applied separately to each host and never baked into the prepared
snapshot.

enforced_by: review

### R-DADGY: A custom base's own authentication

A custom base's existing authentication is preserved in the prepared snapshot and may be inherited by hosts created from
it, for agents whose recipe choice is None. Because that authentication comes from a user-supplied base image rather
than Farhelm storing or shipping credentials on the user's behalf, it sits outside R-RCF9H: Farhelm neither inspects nor
strips it, the base's author is responsible for that content, and prepared snapshots are not promised to be free of
inherited credentials.

enforced_by: review
