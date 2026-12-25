+++
participants = ["crates/farhelm-common","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/provisioning","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/checkouts","crates/farhelm-proto","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm","crates/farhelm-supervisor/src/service/core"]
parts = ["environments-credentials", "harness-claude"]
+++

# Agent credentials on a host

The files the helm writes into a host's supervisor state directory for agent launches to use, and that supervisors of
other versions read: the agent-credentials file and the GitHub token file. The helm writes them, through provisioning
commands on environment hosts and through the supervisor's `SyncCredentialFile` handler on ordinary SSH hosts, and
through that handler removes both from this machine's local host when taking it over (R-QXX9C); the supervisor's launch
reads them at spawn. Which credentials a user can pick, and where, is the environments-credentials part.

## Summary

**The agent-credentials file**

- R-Q5FB2: The stdin uploader (environment hosts) or `SyncCredentialFile` (ordinary SSH hosts) atomically replaces one
  mode-0600 `agent-credentials` file in the supervisor's state directory, bounded to 1 MiB of JSON.
- R-ZCNA5: The agent-credentials file maps Claude and Codex API endpoint selections to fixed environment names (list in
  detail). A tokenless Claude endpoint gets the fixed placeholder `farhelm-tokenless` in `ANTHROPIC_AUTH_TOKEN` and must
  ignore the resulting bearer header.
- R-WPGZ2: The helm sends the extended agent-credentials file only after a compatible supervisor (protocol 87 or later)
  connects; until then setup may write the old Claude-only format and leaves a delivered combined file alone.
- R-5XH5Y: An empty credential snapshot unlinks the owned agent-credentials file and Farhelm's staged copies of it.

**The GitHub token file**

- R-EAJ19: The GitHub slot atomically installs a 0600 token file, through stdin (environment hosts) or
  `SyncCredentialFile` (ordinary SSH hosts), at the shared `github-token` path in the supervisor's state directory, or
  for None, unlinks only that file and Farhelm's staged copies of it.
- R-EWAC4: The supervisor's token reader trims the file, rejects an unreadable file with the OS I/O error (never file
  contents) and empty, NUL-containing or invalid-UTF-8 values with fixed errors; a missing file leaves the child
  environment ordinary.
- R-7TQEK: `LaunchSpec`, launch records and host argv and environment never carry the GitHub token.
- R-X41BC: Container environments use the same in-container GitHub token host file.

## Rules

### R-Q5FB2: One private agent-credentials file

On environment hosts the private stdin uploader, and on ordinary SSH hosts the supervisor's `SyncCredentialFile`
handler, atomically replaces one mode-0600 `agent-credentials` file in the supervisor's state directory. The JSON is
bounded to 1 MiB (`MAX_FILE_BYTES` in `crates/farhelm-common/src/recipe_credentials.rs`); the protocol's bound for the
synced file equals it (R-YRX91).

enforced_by:
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_delivery_installs_and_replaces_the_exact_private_file,
test:crates/farhelm-supervisor/src/service/credential_files.rs::the_synced_agent_file_bound_is_the_readers_cap,
test:crates/farhelm-supervisor/src/service/credential_files.rs::refused_content_leaves_the_installed_file_and_is_never_echoed,
review

### R-ZCNA5: Environment names in the agent-credentials file

- Claude API endpoint supplies `ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN`. For a tokenless endpoint the token is
  the fixed nonempty placeholder `farhelm-tokenless` so Claude Code sends turns without prompting for sign-in. The
  endpoint receives `Authorization: Bearer farhelm-tokenless` and must ignore it (R-K9KZ9).
- Codex API endpoint supplies `codex_endpoint` (the base URL and whether the bearer is present) and, if a bearer is
  selected, the bearer in the `env` map as `FARHELM_CODEX_ENDPOINT_TOKEN`.

enforced_by:
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode,
test:crates/farhelm-common/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot, review

### R-WPGZ2: The extended format waits for a protocol-87 supervisor

The helm sends the extended file only after a compatible supervisor connects (protocol 87). Until that connection, setup
can still write the old Claude-only format, and it leaves an already delivered combined file for the connected delivery
path.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::tokenless_codex_waits_for_hello_and_keeps_unstamped_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::setup_leaves_a_combined_launch_file_alone_after_a_lost_reply,
test:crates/farhelm-common/src/recipe_credentials.rs::codex_endpoint_and_token_are_one_snapshot, review

### R-5XH5Y: An empty snapshot removes the file

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_removal_is_not_done_while_a_leftover_copy_stays,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_removes_its_slots_staged_copies, review

### R-EAJ19: The GitHub token file

Beyond R-15CW7 (a recipe's GitHub block selects None or a GitHub-token name): recipes and ordinary SSH hosts persist
optional `github_token_credential` names. The GitHub slot atomically installs 0600 bytes at `github_token::host_file` of
the supervisor's state directory, the shared `github-token` basename, or, for None, unlinks only that file and Farhelm's
staged copies of it: through stdin on environment hosts, and through the supervisor's `SyncCredentialFile` handler on
ordinary SSH hosts.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::github_delivery_replaces_on_push_and_removes_on_reconnect,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::a_removal_is_not_done_while_a_leftover_copy_stays,
test:crates/farhelm-supervisor/src/service/credential_files.rs::a_request_removes_its_slots_staged_copies

### R-EWAC4: Reading the GitHub token file

The supervisor's reader is path-injected. A missing file (NotFound) keeps the ordinary child environment. Other read
failures report the OS error without any file contents. Invalid UTF-8, NUL, and values empty after trimming get fixed
refusals.

enforced_by:
test:crates/farhelm-common/src/github_token.rs::each_injection_reads_the_current_file_and_preserves_unmanaged_environment,
test:crates/farhelm-common/src/github_token.rs::invalid_values_refuse_without_contents_or_partial_environment_changes

### R-7TQEK: The token stays out of launch descriptions

`LaunchSpec`, launch records, host argv and host environment never carry the GitHub token value.

enforced_by: review

### R-X41BC: Containers use the same token file

enforced_by: review
