+++
kind = "harness"
scope = "Claude Code: model and effort choices, Guarded, SDK consent and folder trust, terminal trust edits and conversation capture"
+++

# Claude Code

Claude (Farhelm) runs the installed Claude Code through the Agent SDK. Its conversation reports and permission requests
follow the direct-agents rules. The hooks, transcript checks and trust file edits below apply only to terminal Claude.

Claude Code's launch flags, credentials setup, the opt-in workspace trust edit, and the Claude-specific rules of
conversation tracking. Farhelm supplies Claude only API endpoint credentials, never a subscription login or OAuth token
(R-RCF9H in the global part); signing in with a subscription is the user's own step on the host (R-7GQP7). The Claude
rules of Restart itself (the missing transcript, the transcript check) are in the sessions-restart part (R-KFY26,
R-8DKG3). Muse shares Claude's positional attribution (R-4425D) and its pin rules (R-9V221, in the harness-muse part).
R-ANTM3, in the launch-agent-options part, lists every harness's Guarded flags.

## Summary

**Launch and credentials**

- R-01MKA: Offer Fable, Opus, Sonnet, custom IDs and five efforts via flags or SDK. Claude (Farhelm) borrows the
  catalog. A model alone selects terminal Claude.
- R-7GQP7: Claude Code authenticates directly with a consumer subscription, unmodified.
- R-K9KZ9: For tokenless Claude endpoints set `ANTHROPIC_AUTH_TOKEN=farhelm-tokenless`. The endpoint must ignore
  `Authorization: Bearer farhelm-tokenless` (accepted caveat).
- R-BEPWX: On each recipe host seed only the missing first-run setting in default ~/.claude.json once in either
  credential mode (R-AHMF8).
- R-DJAXT: On disposable session hosts also seed missing Claude home trust (R-AHMF8).
- R-3TB7V: On upgrade remove the three legacy keys once from ~/.claude/settings.json only if Farhelm stamped it
  (R-AHMF8).
- R-C9DAM: Linux Claude has treated BROWSER as an executable name, breaking template forwarding. Agents can call
  `farhelm agent open-url` directly.

**Workspace trust**

- R-VMD4Q: Only the user can enable Claude (Farhelm) per helm (default off, R-XAMK5). Disabling it blocks starts and
  resumes but leaves running sessions and reattachment alone.
- R-83Q6H: Folder trust defaults off. It permits a best-effort terminal edit. Claude (Farhelm) requires it on every
  start and resume without editing trust. Pin the resolved folder through approval and launch. Before project code runs
  refuse uncertain trust, even if Claude already trusts the folder. Home and its parents are allowed.
- R-H5FQP: Claude trust edits are opt-in on hosts that follow Settings and best effort everywhere.
- R-B1YP7: Apply file-based trust at agent launch after preparing the working directory.
- R-5CP6T: Changing Claude trust leaves path previews valid.
- R-CF5ZA: Lead trust help with the terminal settings edit and the sign-in and state it touches. Terminal Claude can
  still ask about trust. Claude (Farhelm) cannot. Explain in Settings and at launch that project hooks, commands and
  servers may run without asking.
- R-RBSN0: The Claude trust caution explains the unlocked exit-save race, possible future vendor changes, and that
  continued safety cannot be promised (accepted limits).
- R-0E0D6: Granting trust permits repository hooks and commands just like Yes.
- R-7B6RE: Atomically replace the file changing only that folder's trust key.
- R-N049R: Farhelm waits on Claude's advisory lock and never takes over a stale one; a writer stalled past Claude's
  stale-lock threshold can still lose an update (accepted).
- R-40REP: The launch-time edit never adds trust for the session's home or its parents (root included); if the exact
  home is already trusted, a launch there needs no edit or warning.
- R-AMEWY: Farhelm skips the Claude trust edit when the login shell gives no usable absolute home or a relative
  `CLAUDE_CONFIG_DIR`; the session still starts and Claude may ask.
- R-MMSDP: A launch or Delete never fails because the Claude trust edit failed.
- R-TG45F: Trust added on a new managed checkout's initial Claude launch is removed, best effort, at archive or
  missing-retirement; other trust edits stay.
- R-GBBY9: Record trust added by structured Claude at checkout creation for removal at archive.

**Conversation capture**

- R-4425D: Claude and Muse attribution is positional (the first process above the hook's trampolines); Farhelm never
  recognizes them by executable, command line or environment.
- R-PEF8B: Claude's first admitted selecting report pins its emitter (pid and start token) and ancestry; later reports
  from that process may change the conversation, and a nested Claude that inherited the credential cannot replace or
  withdraw it (ancestor correction: R-KG3RV; release: R-SHFRY).
- R-KG3RV: A recorded ancestor's Claude report corrects pin and conversation with one notification per launch; a nested
  Claude that reports first may be followed until the parent next reports (known gap).
- R-R4BC1: Claude's injected `Stop` hook is an ordinary selecting report under the same pin; a `Stop` refused by the pin
  is acknowledged silently, with no warning or change.
- R-SHFRY: A dead Claude pin releases only for an emitter whose chain lacks it, never on unavailable evidence; the pin
  survives a supervisor restart, clears on relaunch, and an aborted relaunch does not restore it.
- R-3RSJY: Farhelm subscribes to Claude's `SessionStart` and `Stop`, not `SubagentStop`, and the hook refuses reports
  carrying a recognized sub-agent marker.
- R-37YHE: Claude sessions running across the pinning upgrade start unpinned and keep their old command line without
  `Stop` until relaunch; no upgrade machinery compensates (accepted).
- R-F3C0Y: Farhelm keeps Claude's reported transcript path only until a finished turn is recorded (R-KFY26), to check
  after Restart's stop if the file exists; it is never read or watched.

## Rules

### R-01MKA: Claude models and efforts

The launcher suggests `claude-fable-5-2` (family `fable`), `claude-opus-5-6` (`opus`) and `claude-sonnet-5-6`
(`sonnet`), and lists `claude-fable-5` (`fable`) under Older models. It also accepts literal custom IDs. Every Claude
launch, with or without a chosen model, offers low, medium, high, xhigh and max effort. Terminal Claude takes `--model`
and `--effort`. Claude (Farhelm) borrows that catalog so a model alone still selects terminal Claude. It passes both
choices through the SDK.

enforced_by: test:crates/farhelm-helm/src/launches.rs::claude_catalog_matches_the_model_and_effort_pickers,
test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
test:crates/farhelm-proto/src/launcher.rs::a_direct_variant_shares_its_drivers_models_without_owning_them,
test:crates/farhelm-helm/src/launches.rs::explicit_choices_use_each_harnesses_documented_flags

### R-7GQP7: Claude subscriptions are unmodified

Farhelm does not modify or intermediate that authentication.

enforced_by: review

### R-K9KZ9: Tokenless Claude API endpoints

When a recipe or ordinary SSH host selects a Claude API endpoint without a named token, Farhelm sets
`ANTHROPIC_AUTH_TOKEN` to the fixed nonempty placeholder `farhelm-tokenless` (R-ZCNA5). Claude Code treats an empty or
unset token as signed out and refuses turns with a login prompt. Setting `ANTHROPIC_API_KEY` would trigger a custom-key
confirmation dialog in the terminal.

Claude Code has no flag to omit `Authorization` for direct `ANTHROPIC_BASE_URL` endpoints. The endpoint must ignore
`Authorization: Bearer farhelm-tokenless`. A gateway that rejects that header or requires custom headers belongs under
None (R-WFWGH).

enforced_by:
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_environment_carries_only_the_selected_mode,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/credential_delivery.rs::drift_claude, review

### R-BEPWX: Claude's first-run setting on recipe hosts

The two credential modes are None and API endpoint. Only the default config file is touched: a recipe that selects a
different Claude config file can provide its own first-run choices there.

Why: this lets Claude skip its introductory setup when it has credentials.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::claude_onboarding_retries_without_interrupting_credentials,
review

### R-DJAXT: The home trust entry on disposable hosts

Existing choices take precedence, as for the first-run setting: setup only adds a missing entry.

Why: so Claude can inherit that trust in checkouts below home.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::disposable_claude_onboarding_adds_only_the_home_trust_key

### R-3TB7V: One cleanup of Claude's legacy keys

An automatic edit R-AHMF8 allows: it removes only what an earlier Farhelm delivery left.

enforced_by:
test:crates/farhelm-helm/src/provisioning/agent_endpoints.rs::claude_cleanup_preserves_unrelated_and_absent_settings,
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::stamped_claude_cleanup_gates_only_its_launch_environment

### R-C9DAM: Claude Code and BROWSER

Not every harness reads BROWSER as a command template: Claude Code on Linux was observed (2.1.296) to pass the entire
value as an executable name.

enforced_by: review

### R-VMD4Q: Consent to use the SDK

Ask in Settings or on first interactive use, with Cancel selected. Explain whose account Claude uses, possible charges
and the subscription risk the user accepts (R-XAMK5). Preserve the draft. A template, import, approval or trust setting
cannot grant consent. While disabled, refuse unattended starts and resumes before stopping anything and point to
Settings → Agents → Claude Code → Allow Claude (Farhelm). Once enabled, ordinary approval and restart checks still
apply.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::claude_direct_requires_explicit_account_consent,
test:crates/farhelm-helm/src/store/config_bundle.rs::claude_direct_consent_never_travels,
test:crates/farhelm-helm/src/sessions_tests.rs::claude_restart_binds_the_saved_launch_and_checks_current_consent, review

### R-83Q6H: Claude's trust switch

Settings → Agents → Claude Code controls folder trust. The terminal edit follows R-40REP, R-H5FQP and R-AMEWY. For
Claude (Farhelm), pin the resolved destination folder through approval and launch. Refuse missing trust or uncertainty
before project code runs, even if Claude already trusts that folder. Check the current switch even on a saved launch
(R-QWGG7).

Claude (Farhelm) can start in home or a folder above it. R-40REP keeps the terminal edit out of those folders because
Claude would extend the saved trust to everything below. Claude (Farhelm) saves no trust, and the launcher falls back to
home.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::trust_agents_are_listed_at_their_own_numbers,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_readiness_binds_the_wrapped_command,
test:crates/farhelm-helm/src/launches.rs::claude_admission_rechecks_both_switches,
test:crates/farhelm-supervisor/src/launch.rs::claude_trust_launch_is_opt_in_and_best_effort_after_ready

### R-H5FQP: Opt-in, and best effort everywhere

Best effort also holds in session-owned environments, where trust is automatic.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::claude_trust_launch_is_opt_in_and_best_effort_after_ready

### R-B1YP7: Trust is applied at launch

Not when the checkout is created.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_applies_saved_workspace_trust_before_exec

### R-5CP6T: The path preview stays valid

enforced_by: review

### R-CF5ZA: The trust help names the mechanism

Lead with the terminal mechanism. Claude has no supported switch, so Farhelm edits the settings file (normally
~/.claude.json), which also holds sign-in and per-directory state. Terminal Claude can still ask. Claude (Farhelm)
cannot. Explain in Settings and at launch that project hooks, commands and servers may run without asking.

enforced_by: review

### R-RBSN0: The trust caution and its accepted limits

The caution explains that Claude's unlocked exit save can lose either writer's update, that future Claude versions may
change the file or its locking without notice, and that Farhelm cannot promise continued safety. Those are accepted
limits of the edit: Claude's own unlocked exit save can race it and lose an update, and future vendor format or locking
changes can break the integration; no check proves compatibility forever.

enforced_by: review

### R-0E0D6: Trust has the same effect as Yes

enforced_by: review

### R-7B6RE: Only that directory's key

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_round_trip_preserves_other_keys_mode_and_symlink,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_refuses_non_objects_and_leaves_no_debris

### R-N049R: Claude's advisory lock

The advisory lock has the same accepted limit as Claude's own writers: a writer stalled past Claude's stale-lock
threshold can publish an old snapshot after another writer takes over the lock, losing an update in either direction.
This is an accepted trade-off of editing Claude's file.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_waits_then_refuses_foreign_lock

### R-40REP: Home and its parents

Claude inherits trust in directories beneath a trusted project.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_resolves_only_projects_outside_the_home_ancestor_chain,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::an_already_trusted_canonical_home_needs_no_edit

### R-AMEWY: When the edit is skipped

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_requires_an_absolute_config_override,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_rejects_unset_empty_and_relative_home,
test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_skips_trust_when_home_is_unusable_or_is_the_working_directory

### R-MMSDP: Trust edits never fail a launch or Delete

This holds for adding and for removing trust.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::claude_trust_launch_is_opt_in_and_best_effort_after_ready,
review

### R-TG45F: Removing trust Farhelm added

An archive refusal leaves the directory and the trust in place. Trust added by a later launch in a checkout, or by a
launch in a directory the user chose, stays.

Accepted gap: removal is best effort.

enforced_by: test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_survives_a_refused_archive,
test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_cleanup_is_off_reply_path_and_fences_reuse

### R-GBBY9: Recording trust for removal

Beyond R-TG45F (trust added on a new managed checkout's initial launch is removed at archive): the record is made by the
launch that creates the checkout and applies trust.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::recovered_create_preserves_the_first_claude_trust_record

### R-4425D: Positional attribution

The emitter is the first process above the hook's narrow shell trampolines, at any depth below the session's agent
terminal's root process, so resident wrapper chains keep reporting. No executable, command-line or environment rule
recognizes Claude or Muse.

Why: those are vendor details that change independently of Farhelm. Claude's native binary is named after its version
and npm installs run under `node`, so an image rule would have to track install layouts, and the injected `--settings`
hook may change on its own.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::claude_attributes_a_hook_under_a_two_level_wrapper,
test:crates/farhelm-supervisor/src/procs.rs::muse_admits_its_hook_below_resident_wrappers_without_image_identification,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_two_level_resident_wrapper_captures_and_resumes_claude, review

### R-PEF8B: Claude's pin

The first admitted selecting report pins its emitter by pid and start token and records every ancestor through the
terminal's root process. Later reports from that process may change the conversation; a nested Claude that inherited the
reporting credential cannot replace or withdraw it. Reports from the same emitter preserve the originally recorded
ancestry.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_refuses_descendants_rivals_and_reused_pids,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_stop_selects_without_session_start_and_preserves_pin_ancestors

### R-KG3RV: Ancestor correction

The notification explains what a Restart before the correction would have resumed.

Known gap: a nested Claude that reports first may be followed until the parent next reports, at start, resume, `/clear`,
compact or the end of a turn.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
test:crates/farhelm/tests/e2e/hook_identity.rs::child_first_claude_capture_is_corrected_by_stop_and_resumes_parent

### R-R4BC1: Claude's `Stop` hook

`Stop` reports the current conversation ID; it is not a confirmation of a prior `SessionStart`. It can establish the
first pin, update the pinned process's conversation, or correct a child-first selection when a recorded ancestor
reports, under the same capture rules. An admitted `Stop` also records a finished turn for its conversation, which
decides whether Restart checks the transcript file (R-KFY26). When the pin refuses a rival emitter's `Stop`, Farhelm
acknowledges it without changing the binding, pin, offer or notifications and without a refusal warning.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_stop_selects_without_session_start_and_preserves_pin_ancestors,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_stop_corrects_child_first_capture_and_notifies_once,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::a_finished_turn_keeps_claudes_capture_a_plain_id,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_stop_silences_rivals_but_preserves_validation_and_write_errors

### R-SHFRY: When the pin releases

A pin proven gone, reused or not running releases only when its identity is absent from the incoming report's complete
chain, so a descendant cannot inherit authority after the pinned process exits. Unavailable process evidence never
releases it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_refuses_descendants_rivals_and_reused_pids,
review

### R-3RSJY: Which Claude hooks Farhelm subscribes to

The hook refuses a report carrying a sub-agent marker its adapter recognizes.

enforced_by: test:crates/farhelm/src/hook.rs::child_marked_claude_stop_callbacks_preserve_the_latest_report, review

### R-37YHE: Sessions running across the pinning upgrade

The upgrade is the one that introduced the pin and the injected `Stop`. If a parent's report was lost, a nested Claude
carrying a reporting hook can report first and be followed until an ancestor reports at start, resume, `/clear`, compact
or the end of a turn.

enforced_by: review

### R-F3C0Y: The transcript path is checked, never read

The path is kept beside the conversation ID. Captures stored as bare IDs (R-D91AD) are resumed unchecked.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::only_a_claude_report_stores_its_transcript_beside_the_id,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::a_finished_turn_keeps_claudes_capture_a_plain_id,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked
