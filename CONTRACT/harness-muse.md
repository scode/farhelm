+++
kind = "harness"
scope = "Muse Code: model and effort choices, flags, screen-reader states, per-launch hooks, resume by UUID, positional pinning, deferred /clear, pointer as developer context, trust switch"
+++

# Muse

Muse Code's launch choices, status reading, hooks and the Muse-specific rules of conversation tracking. Muse shares
Claude's positional attribution (R-4425D) and pin rules (R-9V221 points at them), and its trust switch is one of three
(R-83YSA, in the harness-codex part).

## Summary

**Launch and status**

- R-J6HT3: The launcher suggests three Muse models (list in detail) and accepts literal custom IDs. Farhelm passes the
  model with `--model` and the effort with `--reasoning-effort`.
- R-50J8Y: All three Muse suggestions offer minimal, low, medium, high and xhigh effort. `muse-ember-1.1`, custom IDs
  and launches with no model chosen also offer max.
- R-JP4QM: Muse Guarded is `muse --permission-profile :auto-review` (AI reviewer and workspace sandbox); YOLO is
  `muse --yolo` (no approval prompts or sandbox, workspace trusted for the run).
- R-WY0MX: Muse's reader recognizes Working, Thinking, Calling tools and the composer at rest. Recognized trust,
  question and shell approval dialogs read Waiting even during work. The model picker preserves status. Unfamiliar
  layouts can miss a wait (limits in detail).
- R-SHZAK: Muse's trust setting adds `--trust-workspace` to agent launches Farhelm composes in any directory; with it
  off, YOLO or Muse's own configuration can still grant trust.
- R-90Y1P: Muse is subject to the agent-version support rule (R-J5SR4).

**Hooks**

- R-YMM23: Muse 1.4.14 or later receives per-launch `SessionStart` and `Stop` hooks, with no plugin installation,
  approval or edit to Muse's own configuration, and no version probing.
- R-3G469: Muse's `SessionStart` hook receives the instructions pointer as developer context; its `Stop` hook omits the
  announcement.
- R-H80P0: Muse has no vendor-output exception to the hook invisibility rule.

**Conversation tracking**

- R-YXRX4: A Muse conversation becomes known at the first prompt; Restart resumes the reported UUID with
  `muse resume <conversation-id>`, keeping the permission flags.
- R-95QEF: A supported Muse that cannot report still launches; without a captured conversation, Restart explains why it
  is unavailable.
- R-9V221: Muse uses Claude's process pin, ancestor correction, dead-pin release and relaunch rules, with a Muse
  correction notification once per launch.
- R-SQ07F: Muse `SessionStart` and `Stop` both select the current UUID; a rival `Stop` is acknowledged without mutation
  or warning. When pin liveness is unavailable, a `Stop` is tried again for a limited time (R-ARERC), then acknowledged
  the same way.
- R-5QE7A: Muse reports carrying `agent_id`, `subagent_id` or `child_session_id` child markers are refused, malformed
  markers included (known gap in detail).
- R-YQAYC: Muse needs no transcript check or versioned ownership proof; its pinned captures use ownership version 0.
- R-XW9NN: After Muse `/clear` or `/new`, the previous captured conversation can remain the Restart target until the
  next prompt's report arrives (known gap).
- R-TS7Y1: Farhelm never discovers a Muse conversation from its session files or index.

**Launches from before the integration**

- R-HDBQ0: Existing Muse agent launches gain the Muse integration's hooks at their next start through their stored
  `{farhelm_args}` (except with a bare `--` in Custom flags, R-Q6EV7).
- R-SWTV0: Existing Muse launches keep their missing resume command; Restart explains there is none until the session is
  recreated; nothing backfills one.

## Rules

### R-J6HT3: Muse models and family words

The launcher suggests `muse-wonder-1.0` (family `wonder`), `muse-ember-1.1` (`ember`) and `muse-spark-1.3` (`spark`).

enforced_by: test:crates/farhelm-helm/src/launches.rs::muse_catalog_matches_the_model_and_effort_pickers,
test:crates/farhelm-helm/src/launches.rs::explicit_choices_use_each_harnesses_documented_flags,
test:crates/farhelm-helm/src/launches.rs::a_retired_catalog_model_requires_an_explicit_agent

### R-50J8Y: Muse effort per model

Muse rejects `none` with `--provider meta` and gates `ultra`. For suggested models Farhelm follows Muse's `/effort`
menu, which offers `max` only on Ember. Muse starts without a warning with `--reasoning-effort max` even on Wonder and
Spark or with no `--model`. Farhelm therefore allows the full range through max when the user leaves the model to Muse
or types a custom ID. Startup alone does not establish which effort the model uses.

enforced_by: test:crates/farhelm-helm/src/launches.rs::muse_catalog_matches_the_model_and_effort_pickers,
test:crates/farhelm-helm/src/launches.rs::muse_compiler_checks_effort_with_and_without_a_catalog_model

### R-JP4QM: Muse's commands

enforced_by: test:crates/farhelm-helm/src/launches.rs::request_defaults_compile_to_guarded_flags,
test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv, review

### R-WY0MX: What Muse's screen reader recognizes

The work indicator sits above the composer. Only the workspace-trust menu counts for the trust hint. The user opens
`/model` to change a setting, so its choices are no evidence of a wait.

Known gap: the verified in-conversation layouts are a single `request_user_input` question with choices and a
single-stage shell approval with the approval judge off. Other layouts, including any different prompt after automatic
review, can look idle if the composer is still visible. Screens with no recognized content use generic activity status.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_reader_recognizes_only_a_current_trust_question,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_dialogs_take_precedence_over_work,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_model_picker_preserves_status,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_working_indicator_must_sit_above_the_current_composer,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_unrecognized_screens_keep_generic_history

### R-SHZAK: Muse's trust argument

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses, review

### R-90Y1P: Muse follows the version support rule

enforced_by: review

### R-YMM23: Per-launch hooks for Muse

Muse 1.4.14 is the verified minimum. Farhelm does not probe versions or add compatibility code for older Muse (R-J5SR4).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_placeholder_arguments_honor_hook_policy_on_start_and_resume,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_hook_argv_roundtrips_json_and_shell_quoting, review

### R-3G469: The pointer as developer context

This applies to Muse launches that get Farhelm's hook; the pointer is the one-line instructions pointer of R-ANJE2.

enforced_by: review

### R-H80P0: No vendor-output exception for Muse

Beyond R-EM332 (a hook Farhelm attaches is invisible in the session whether it works or fails): unlike Codex's
hook-trust warning (R-V4SDY), no line Muse prints is a documented exception.

Why: Muse's hooks were observed to print nothing on the terminal on success or failure.

enforced_by: review

### R-YXRX4: Muse resume

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_two_level_resident_wrapper_captures_and_resumes_muse,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_placeholder_arguments_honor_hook_policy_on_start_and_resume

### R-95QEF: A Muse that cannot report

enforced_by: review

### R-9V221: Muse uses Claude's pin rules

The rules are the pin (R-PEF8B), ancestor correction (R-KG3RV), and dead-pin release and relaunch (R-SHFRY). When a
recorded ancestor corrects the pin and conversation together, Farhelm posts a Muse-worded notification once per launch,
which stays unresolved.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_refuses_descendants_rivals_and_reused_pids,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_stop_corrects_child_first_capture_and_notifies_once,
test:crates/farhelm/tests/e2e/hook_identity.rs::child_first_muse_capture_is_corrected_by_stop_and_resumes_parent

### R-SQ07F: Muse `Stop` selects

A rival `Stop` is one the pin refuses.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_stop_selects_without_session_start_and_preserves_pin_ancestors,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_stop_silences_rivals_but_preserves_validation_and_write_errors

### R-5QE7A: Muse child markers

The hook's Muse parser keeps the `agent_id`, `subagent_id` and `child_session_id` evidence for the common child refusal,
including the rejection of malformed markers.

Known gap: the observation behind this covers the observed reminder children, not every possible Muse child.

enforced_by: test:crates/farhelm/src/hook.rs::muse_child_markers_preserve_the_parent_report, review

### R-YQAYC: No transcript check or ownership proof

Muse keeps ownership version 0 and no versioned ownership proof, like Claude.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_corrects_ancestors_once_and_keeps_version_zero_resume

### R-XW9NN: Deferred reports after `/clear` and `/new`

`/clear` and `/new` change the UUID at once but Muse defers the next `SessionStart` until prompt submission, so the old
capture can stay the Restart target until that report.

enforced_by: review

### R-TS7Y1: No discovery from Muse's files

Beyond R-H4XZZ (identity comes only from the harness's report): Muse's session files and session index are never a
source.

enforced_by: review

### R-HDBQ0: Older Muse launches gain hooks

Muse agent launches created before the Muse integration derive it from their stored harness.

enforced_by:
test:crates/farhelm-proto/src/session_launch.rs::muse_launches_derive_their_kind_without_backfilling_resume,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::muse_reporting_keeps_plain_ids_and_historical_launch_contracts

### R-SWTV0: No backfilled resume command

Restart explains that there is no resume command until the session is recreated; no backfill or migration synthesizes
one. This is a feature-level compatibility choice (R-7J8AC), not a change to the supported installation update path.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::helm_shaped_launches_get_the_restart_the_helm_composed_for,
test:crates/farhelm-helm/src/launches.rs::older_muse_launches_keep_named_start_without_backfilling_resume,
test:crates/farhelm-proto/src/session_launch.rs::muse_launches_derive_their_kind_without_backfilling_resume
