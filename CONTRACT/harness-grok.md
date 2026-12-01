+++
kind = "harness"
scope = "Grok: flags and --no-leader, no model/effort choice, report attribution and pinning, UUID selection, resumability checks, opt-in hooks"
+++

# Grok

Grok's launch command and the Grok-specific rules of conversation tracking. Hook setup for Grok (an opt-in shared with
Antigravity) is in the agent-integration part; the cross-harness Restart promises are in the sessions-restart part.

## Summary

**Launch**

- R-1HHAJ: Grok runs the official `grok` CLI: Guarded is `grok --no-leader --permission-mode auto` (Grok's auto-review
  classifier); YOLO is `grok --no-leader --always-approve`.
- R-DGSFQ: Farhelm offers no Grok model picker and no effort picker, and refuses model and effort choices for Grok.
- R-SJG9F: Every generated Grok command, fresh and resume, keeps `--no-leader`.
- R-VCH5M: A Grok resume keeps the permission flags before `--resume <conversation-id>`, but Resume is not offered until
  capture has verified an exact conversation.
- R-R817Q: Grok uses generic activity status.

**Hook files**

- R-HR0F4: Grok's hooks/farhelm.json and Antigravity's Farhelm plugin folder belong to Farhelm and may be replaced or
  removed whole; manual hooks elsewhere still work.

**Conversation tracking**

- R-ZWC3B: Grok uses the positional corridor, and its emitter, under the session's terminal, must carry a standalone
  `--no-leader` in its option region (before any `--`).
- R-5JY58: Farhelm pins the first admitted Grok reporter and its ancestors; a recorded ancestor's next `SessionStart`
  replaces a child-first selection with one notification per launch (known gaps in detail).
- R-J5WYD: Only a Grok `SessionStart` with source `new` or `load` and an RFC3339 timestamp selects a UUID;
  `UserPromptSubmit` and `Stop` only enrich it, and child-marked callbacks never select.
- R-AZTQ6: Grok ordering: a different UUID needs a strictly newer timestamp; the same UUID may advance but not lower it;
  enrichment inherits the selection's timestamp; the order survives a supervisor restart (ancestor correction in
  R-P5SW6).
- R-BJG3D: A Grok UUID is resumable only while its exact updates file starts with a matching record and its sibling
  summary is a complete bounded document with the same UUID; a valid prefix is not enough.
- R-MJ1HM: At Restart, missing or mismatched Grok evidence withdraws the offer but keeps the selected UUID; Farhelm
  never derives a path, scans Grok history or picks another conversation.
- R-YA6QK: A Grok `/new` stays pending until a later event supplies its path; if Grok exits first, the previous UUID can
  remain the last known selection (accepted).

## Rules

### R-1HHAJ: The Grok command

Grok is both a structured harness and a durable agent kind. The flags are separate argv elements, and a resume keeps
them before `--resume {conversation} {farhelm_args}` (R-VCH5M).

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv

### R-DGSFQ: No model or effort choice

Why: those command-line contracts have not been verified.

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_rejects_unverified_model_choices, review

### R-SJG9F: Always `--no-leader`

Why: the shared leader is outside the tracked process's ownership boundary, while a private leader still permits Grok's
native subagents.

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-supervisor/src/procs.rs::grok_requires_no_leader_before_the_option_boundary

### R-VCH5M: Resume keeps the flags, and waits for a verified conversation

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::grok_resume_argv_fills_only_the_verified_uuid

### R-R817Q: Generic status

enforced_by: review

### R-HR0F4: Hook files Farhelm owns

Grok's file is hooks/farhelm.json under `$GROK_HOME` (normally ~/.grok). Opt-in hook setup may replace the whole Grok
file, and the Antigravity removal instructions may tell the user to delete the whole folder. Existing manual hooks
elsewhere still work.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_file_grok_bytes_use_the_supervisor_override,
review

### R-ZWC3B: The Grok corridor

Farhelm attributes a Grok report to the process that ran the hook, after skipping hook trampolines. Missing emitter
argv, or the option beyond the `--` boundary, cannot establish that the emitter uses an owned backend.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::grok_requires_no_leader_before_the_option_boundary,
test:crates/farhelm-supervisor/src/procs.rs::grok_requires_the_emitters_own_backend_evidence

### R-5JY58: Grok's pin and ancestor correction

Farhelm pins the first admitted Grok reporter and its recorded ancestors. Later reports from a nested process cannot
replace the pinned parent's selection. A recorded ancestor's next `SessionStart` replaces a child-first selection and
records a notification once per launch.

Known gaps: a nested process can report first if the parent has not yet reported, and a conversation stored before the
upgrade that introduced the pin can have no pin.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection,
test:crates/farhelm-supervisor/src/procs.rs::grok_attributes_the_nested_reporter_and_keeps_its_ancestors, review

### R-J5WYD: What a Grok callback may select

`UserPromptSubmit` and `Stop` may supply an exact path, as saved-record evidence, only for the selected UUID; they
cannot replace it or correct a child-first selection. Child-marked callbacks never select a top-level conversation.

enforced_by: test:crates/farhelm/src/hook.rs::grok_requires_ordering_only_for_session_start,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::enrichment_is_confined_to_the_selected_uuid

### R-AZTQ6: Grok ordering

A selection stores the callback's canonical RFC3339 timestamp in the locator. An equal repeat of the same UUID preserves
an established path and may fill an absent one. Enrichment must match the selected UUID. This locator transition is what
makes the order survive a supervisor restart. A recorded ancestor's correction is R-P5SW6.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::different_sessions_require_a_strictly_newer_selection_time,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::repeated_session_start_is_monotonic_for_one_uuid,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::enrichment_is_confined_to_the_selected_uuid,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_selection_survives_enrichments_made_while_no_supervisor_runs

### R-BJG3D: Grok readiness

Readiness requires the bounded no-follow first record of the exact reported absolute updates.jsonl to use the observed
`_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a complete,
bounded UTF-8 JSON document carrying the same UUID at `info.id`. Farhelm checks that pair at report admission and
immediately before Resume (R-WAVPT).

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/grok.rs::exact_updates_and_sibling_summary_gate_resume

### R-MJ1HM: Restart's Grok evidence check

Missing or mismatched evidence withdraws the resume offer while preserving the selected UUID and timestamp.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-YA6QK: A `/new` delivery race

A fresh `/new` normally stays pending until a later subscribed event supplies its path. If Grok exits or crashes before
the replacement `SessionStart` callback arrives, the previous UUID can remain Farhelm's last known selection. This
accepted delivery race does not weaken validation of callbacks that do arrive.

enforced_by: review
