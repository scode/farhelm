# Starting a session's program: internals

Rules for changing the launch path itself: the launch spec files and their lifetime, the evidence shapes behind launch
error classification, how command text is filled and turned into one Bash line, and where secrets enter the spawn.

## Summary

**Screens and launch evidence**

- R-3K83N: A dead terminal shows exactly what its emulator holds: the supervisor takes no screen snapshot before
  stopping, stores no frame and paints none; do not reintroduce one.
- R-J7NRA: The one sentinel-less launch error is a login shell or scope wrapper that died before the shim ran,
  recognized only by its full evidence shape; an absent or unreadable terminal does not qualify.
- R-1MYE3: New specs carry `scope_waypoint_expected`, and only specs with it use the waypoint diagnosis; older scoped
  specs keep the two-suspect explanation, unscoped commands blame the shell, and a failed wrapper exec writes the
  ordinary sentinel.

**Launch spec files**

- R-SSCZG: A launch spec holds nothing its row lacks but transient inputs (a create's prompt, a named start's or named
  Restart with's argv, the blocked-agent instruction) and the nonsecret endpoint settings R-1N0VC names.
- R-K3WHQ: Removing launch specs is tidiness, not a credential boundary; the shim, create, startup sweep, settled-launch
  cleanup and Delete remove them.
- R-39ZW1: The `.waypoint` follows the launch spec's generation cleanup and superseded-launch sweep; orphan waypoints go
  too.
- R-1C96D: The startup sweep keeps every profile record (`.codex-profile`); unwind once nothing of the launch runs, a
  superseding Restart and Delete unlink the file it names (regular `farhelm-` files only) best-effort.
- R-65KE4: `LaunchSpec::browser_command` is optional with a serde default and holds the absolute session `farhelm` plus
  `agent open-url -- %s`.

**Command text**

- R-PXZD1: A command launch keeps two transient forms at spawn: the `shell_words` projection for metadata and policy,
  and the original text for execution.
- R-39VVF: Placeholder filling replaces only Bash-certified unquoted placeholder spans that match the literal slots,
  with single-quoted values; all other source bytes survive.
- R-PFKXB: Stored rows decode with the original shape checks only; the placement check runs at save and admission, at
  spawn, and in Restart before the previous agent stops.
- R-CFJJ1: Conversation decoding and working-directory and trust filling keep their existing boundaries; hook arguments
  are computed once for both representations.
- R-50Q1S: A wrapped agent launch keeps a literal vector for metadata and builds its line from the raw stored prefix
  plus each composed suffix word single-quoted.
- R-FCRXR: The editor keeps raw word slices but shape-checks with the literal splitter; stored wrapper vectors keep
  their old validation and gain Bash meaning without a migration.
- R-GWC6B: Display of a wrapped launch joins only the prefix raw, then shows the literal agent words quoted.

**Secrets and tests**

- R-1N0VC: Keep the launch spec private. It holds the session token. At spawn, pass managed provider credentials only on
  stdin in `ChildSpec.env` or `AgentChildSpec.env`, never in launch specs or records, logs or host argv or environment.
- R-N26NZ: Host agent, agent-host and tab spawns inject the GitHub token and its Git settings (R-AJ5AV) into the child
  spec's env after `host_child_env` and before the login shell, managed clone and launch shim; Restart reuses the agent
  seam.
- R-9T9EZ: Tests pass inherited browser state explicitly rather than editing or depending on their process environment.

## Rules

### R-3K83N: No painted frames

Beyond R-8W4RD (no picture of a screen is ever taken to be painted into another terminal): what a dead terminal shows is
exactly what its emulator holds and nothing more. The supervisor takes no screen snapshot before stopping a live process
and stores no frame, and a Restart's new host starts with the old history above a blank screen with nothing painted into
it (R-YHMHC).

enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::stop_takes_no_screen_capture_and_replays_none,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen

### R-J7NRA: The launch error with no sentinel

The full evidence shape is an owned dead terminal, the launch spec still unconsumed, and no sentinel. The wrapper is the
`systemd-run` scope wrapper.

enforced_by:
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::a_wrapper_failure_is_recognized_only_by_its_full_shape,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::an_unscoped_login_shell_startup_failure_classifies_as_error

### R-1MYE3: Older specs and the waypoint

The supervisor sets the bit for a scoped launch. An older scoped spec without the bit keeps the two-suspect explanation
(shell or wrapper), because it never promised a waypoint. An unscoped command has no wrapper, so its unconsumed spec
already identifies the shell, including for older launches. A failed wrapper exec records the ordinary sentinel with the
wrapper and errno.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::wrapped_launch_records_wrapper_exec_errno_without_consuming_spec, review

### R-SSCZG: What a launch spec holds

A launch spec carries the agent's command line and the session credential. Apart from one launch's transient inputs, it
holds nothing the session's own database row does not already hold, in the same private state directory, for the
session's whole lifetime (the plaintext invocation, and the credential kept so a restart can inject the same one): a
create's initial prompt (appended to the command line; a keyed create's reservation binds it as R-NCDCD and R-KF45V say,
an agent's keyed create keeping only its hash), a named start's or named Restart with's transient argv carrying the
selected conversation, and the blocked-agent instruction a start passes (R-E8CAF): on the command line, for Goose in the
spec's own environment, or for Codex in the spec's `profile` payload (R-R2YMX), whose contents the shim writes to the
profile file. Otherwise that payload holds only what the command line carried before it (R-46AQ9): the selection's
settings, the hook commands, and a recipe's or host's nonsecret endpoint (R-1N0VC), which the supervisor's private
`agent-credentials` file already holds. The row never stores that instruction (R-6K6BY).

enforced_by: review

### R-K3WHQ: Who removes launch specs

The shim unlinks its spec as soon as it has read it; creation removes it if the session never starts; the supervisor's
startup sweep removes specs of sessions that do not exist and of launches a later generation superseded. A
current-generation spec whose launch never reached the shim (a login shell that exited in its rc files, a reboot, or a
stop before launch) may otherwise stay until the session is deleted, whichever path observed the outcome (startup
reconciliation, the runtime observers, or Stop); Delete removes it. Once the startup or periodic observers have recorded
a launch's failure durably, settled-launch cleanup removes its spec with its other artifacts, keeping them whenever
preserving the failure's evidence fails.

Why: apart from R-SSCZG's transient inputs, none of them a credential, the session's database row already holds the same
data in the same private directory for the session's lifetime.

enforced_by:
test:crates/farhelm-supervisor/src/launch.rs::consuming_a_spec_preserves_sibling_evidence_and_rejects_absence,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::sweep_launch_dir_keeps_the_current_launch_and_removes_superseded_ones,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::remove_launch_artifacts_for_session_removes_its_staged_copy,
review

### R-39ZW1: Waypoint cleanup

enforced_by:
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::retaking_a_launch_clears_its_waypoint_fail_closed,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::settled_launch_cleanup_removes_the_shim_artifacts,
review

### R-1C96D: Profile records

The record holds the absolute path the shim wrote (R-R2YMX). A failed create's or relaunch's unwind, a retaken create
and a Delete that races a relaunch unlink their own launch's file; a published Restart unlinks every earlier
generation's; Delete unlinks every generation's. A failed create's unwind unlinks only once its terminal or agent host
is confirmed ended and its process cleanup is confirmed (its host record needs only the first), and a failed relaunch's
only once its process tree is confirmed swept: a launch whose end or cleanup could not be confirmed may still be running
its agent, so the profile and its record stay for the kept session's Restart or Delete. A create that lost to Delete has
no session left, so there they stay behind. Only a regular file whose name starts with `farhelm-` is unlinked: a symlink
or anything else now at the path, or a record naming another file, is left alone with a warning, and its record goes. A
file that fails to unlink keeps its record for a later attempt, except on Delete, which removes the record regardless
because nothing comes back after it. Settling a failed launch leaves the record alone, since the session can still be
restarted or deleted. The startup sweep keeps every record, so a supervisor crash before one of these moments only
postpones the unlink to the session's next Restart or Delete; nothing sweeps the agent's home at startup (R-7NVTN), so a
file whose record or session row is gone stays behind (R-T7RS3).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_failed_confirmation_with_an_unconfirmed_scope_keeps_its_session_until_its_delete,
test:crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs::a_create_lost_to_a_delete_names_the_scope_it_could_not_confirm,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::profile_records_survive_the_sweep_and_go_with_their_file,
test:crates/farhelm-supervisor/src/service/core/host_restart.rs::failed_relaunch_keeps_its_record_when_its_scope_cannot_be_confirmed,
test:crates/farhelm-supervisor/src/service/launch_artifacts.rs::launch_file_names_round_trip_through_the_parser,
test:crates/farhelm-supervisor/src/launch.rs::removing_a_recorded_profile_touches_only_a_regular_file,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_codex_launch_carries_its_overrides_in_a_per_session_profile

### R-65KE4: The browser command in the spec

The serde default is for private specs already written on disk. The value is the absolute `session_farhelm_exe` plus
`agent open-url -- %s`, kept separate from the harness reporter environment.

enforced_by: review

### R-PXZD1: Two forms of a command launch

The existing `shell_words` projection supplies validation, hook policy, launch classification, conversation capture and
the stored resume arguments. The original command or resume text (not the projection) supplies execution.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::command_shell_spec_preserves_source_and_quotes_filled_values,
test:crates/farhelm/tests/e2e/command_shell.rs::restart_and_restart_with_use_their_command_resume_source

### R-39VVF: Certified placeholder spans

A native Bash syntax tree certifies the source spans of unquoted placeholder words; those spans must also match the
existing literal (`shell_words`) placeholder slots. Only those spans are replaced, using single-quoted literal values.
Backtick substitutions are decoded and reparsed with the same grammar before their marker spans are certified.

Why: escaped nested backticks introduce another shell parsing stage, so backtick bodies must be reparsed before their
spans can be certified.

enforced_by: test:crates/farhelm-proto/src/command_shell.rs::original_bytes_survive_and_values_are_not_rescanned,
test:crates/farhelm-proto/src/command_shell.rs::quoted_glued_escaped_and_nonargument_markers_are_refused,
test:crates/farhelm-proto/src/command_shell.rs::real_bash_keeps_replacements_literal_through_backtick_stages

### R-PFKXB: Where the placement check runs

Stored-row decoding keeps the original shape checks, not the placement check. Restart runs the check before stopping the
previous agent.

Why: a previously accepted quoted placeholder must not prevent the supervisor from loading.

enforced_by: review

### R-CFJJ1: Existing boundaries stay

Hook arguments are computed once and used for both the `shell_words` representation and the raw-text execution
representation.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::command_shell_values_reuse_filled_literal_slots, review

### R-50Q1S: The wrapped launch line

The prefix length comes from the stored selection; those raw prefix words are joined with spaces, followed by every
composed suffix word single-quoted with the shared text quoting helper. The working directory and trust, hooks and the
initial prompt are filled before the suffix is quoted.

enforced_by:
test:crates/farhelm/tests/e2e/wrapper_launch.rs::a_structured_agent_wrapper_forwards_start_resume_and_environment,
test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_preserves_raw_spelling_and_join_roundtrips

### R-FCRXR: Stored wrapper vectors

enforced_by: review

### R-GWC6B: Displaying a wrapped launch

enforced_by: review

### R-1N0VC: Managed provider credentials only through stdin

Beyond R-4Z3DG, the terminal host receives managed provider credentials only on stdin in `ChildSpec.env`, and an agent
host likewise in `AgentChildSpec.env`. Keep those credentials out of launch records, logs and the host's own argv and
environment.

The only provider settings in `LaunchSpec` are nonsecret: arguments, and for Codex its endpoint's base URL and the name
of the environment variable holding the token, in the spec's `profile` payload (R-46AQ9). Keep the file private. The
shim reads the session's own bearer token from it (R-SSCZG) and sets `FARHELM_SESSION_TOKEN` in the session's
environment (R-FXNS8).

enforced_by: test:crates/farhelm/tests/e2e/host_creates.rs::the_host_holds_no_credential_or_marker,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer,
review

### R-N26NZ: Where the GitHub token is injected

Beyond R-865TB (the token is read afresh at every host-terminal agent spawn, tab spawn and Restart, before the login
shell): the injection follows `host_child_env` in `ChildSpec.env` and precedes the login shell, managed clone and launch
shim. A directly integrated agent's agent-host spawn does the same in `AgentChildSpec.env`. No protocol or terminal-host
change is needed for it.

enforced_by:
test:crates/farhelm-common/src/github_token.rs::each_injection_reads_the_current_file_and_preserves_unmanaged_environment,
test:crates/farhelm/tests/e2e/host_creates.rs::managed_github_token_is_fresh_for_agents_tabs_and_restart,
test:crates/farhelm/tests/e2e/github_checkouts.rs::a_host_checkout_clone_receives_the_managed_github_token

### R-9T9EZ: Browser state in tests

enforced_by: review
