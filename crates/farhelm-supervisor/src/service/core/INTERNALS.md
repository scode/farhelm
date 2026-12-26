# Supervisor lifecycle verbs and report admission: internals

Rules for changing the supervisor's state, its lifecycle verbs, where a launch carries Farhelm's start hook, and the
claim, pin and compare-and-swap discipline that conversation report admission shares. Each harness's own corridor and
record checks (Codex, Grok, Muse, OMP) are in the child module `crates/farhelm-supervisor/src/service/core/vendor`. The
product promises these implement are in the harness parts and the sessions-restart part; rules here say "Beyond R-..."
where they add to one. Terminals across supervisor restarts are the child module
`crates/farhelm-supervisor/src/service/core/host_handover`.

## Summary

**Tests and startup**

- R-A91E5: Unit tests that need a real terminal run on real hosts (`tests::host_supervisor`).
- R-151MA: A startup sweep deletes the `<state>/snapshots/` directory an older build wrote, so an upgrade does not
  strand captured frames on disk.
- R-MS02T: Supervisor schema 35 stores the seal, and it is loaded at startup.
- R-APPX2: A tab open takes no directory admission and is still safe against the seal, through its lifecycle claim.

**Create and Restart mechanics**

- R-G8JK3: The supervisor appends the prompt's per-harness literal arguments only after cwd and Farhelm-argument
  expansion, in this create's shim spec. A directly integrated agent gets the prompt as its first protocol turn instead.
- R-CMJ6R: A resolved custom agent launch stores its `custom_reporting` flag and compiled resume argv independently; a
  declared custom command uses its own argv and always permits the custom reporter.
- R-SG24V: The `named_session_launch_v1` fingerprint binds the raw selector and argv; creates without a selector keep
  the frozen `session_launch_v1` bytes.
- R-2VF7V: Restart with stores the replacement launch in the transaction that opens the new launch generation, before
  anything spawns, with the working directory fixed.
- R-JYCGP: Restart-mechanics tests that previously restarted a plain command fresh bind a conversation through
  `record_conversation_for_test`, available only under `cfg(test)` or the `test-seams` feature.

**Hook injection**

- R-ACMZQ: Beyond R-H4XZZ, for Claude, Codex and Muse Farhelm passes itself as a per-launch `SessionStart` hook so the
  agent reports its own conversation identity.
- R-T37C2: Hook flags go at `{farhelm_args}` (R-4Y697). Only Claude checks literal words before `--` (past any agent
  wrapper) to skip hooks for `--settings` or `--settings=…` (R-ESR6G), never to infer YOLO, agent type or resume.

**Capture across a named restart**

- R-MMHAC: Goose's named restart clears capture, source and ownership version in the generation-opening transaction, so
  plain Restart cannot aim at the wrong conversation.
- R-Y1EFX: The same clear applies to any kind `AgentHooks::silences` reports as reporter-less under the supervisor's
  opt-out, or when the named start's reporter asset cannot be prepared.
- R-WX9A9: Asset-backed reporters are materialized or verified before deciding whether to keep the old capture; spawn
  still verifies the artifact for injection on its ordinary path.
- R-MK6MW: `PriorRun` keeps the cleared capture columns only for definitive-abort restoration, fenced by the new
  generation; success and ambiguous failures publish the cleared mirror.
- R-JR4XM: No capture is ever seeded from request data; the named-restart and fresh-start clears need no new report
  admission rule or database schema.

**Restart when Claude saved nothing**

- R-0ZB62: A Restart whose Claude capture names a transcript prepares both the resume and the start command, through the
  same pre-stop checks, before stopping anything.
- R-3NW63: If the start command fails the pre-stop checks, the Restart resumes unchecked and logs a warning in the
  supervisor log.
- R-31KTP: The saved-or-not choice is made after the old agent's process tree is stopped or reaped and before the
  restart seed is read; the check never refuses.
- R-K0Y45: The check opens the file without following symlinks or blocking on a FIFO and never reads it; only "not
  found" starts fresh, anything else resumes.
- R-WEHG3: The relaunch carries which command it runs (`LaunchPhase`), so the start text and `{farhelm_args}` start
  expansion go with the start argv; no initial prompt is re-sent.
- R-XV9Y4: A fresh Claude start clears the old capture in the generation-opening transaction, as a named restart's clear
  does; a definitive pre-spawn abort restores it, and the new run's own report installs the next one.
- R-D91AD: Named restarts and bare-ID Claude captures skip the saved-transcript check.

**Running-agent prompt delivery (dormant)**

- R-2PJ97: (Dormant) No activity or attachment lock is held across an await, and prompt delivery never takes the
  target's agent-request fence.

**Report admission**

- R-NNE7T: Report transactions take a capture-only per-session claim, separate from the lifecycle claim, and read the
  current durable binding under it.
- R-9KS5Z: The shared `ReportPin` lives in the nullable JSON column `codex_report_pin`, apart from the locator; its
  historical name and shape serve every pinned kind.
- R-DAA2M: Schema 31 adds the pin column with NULL for existing rows and no backfill.
- R-ARM0G: Pinned admission writes pin and conversation in one CAS (`Store::admit_pinned_conversation`) fencing the
  prior binding, the prior pin and the prior version (details in detail).
- R-PHNHV: Grok finds its reporter in its own configuration; the per-launch opt-in decides whether the supervisor sets
  up Farhelm's file there.
- R-7YANS: Relaunch clears the Muse pin and an aborted relaunch does not restore it; no Muse-specific store column or
  pin migration exists.

## Rules

### R-A91E5: Real hosts in unit tests

Supervisor unit tests that need a real terminal run their sessions on real terminal hosts (`tests::host_supervisor` in
`crates/farhelm-supervisor/src/service/core.rs`).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_unit_test_supervisor_creates_its_sessions_in_real_hosts, review

### R-151MA: The legacy snapshots sweep

It is the one trace left of the old frame store (`sweep_legacy_snapshots_dir`).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::sweep_legacy_snapshots_dir_removes_the_directory_and_its_frames,
test:crates/farhelm-supervisor/src/service/core.rs::sweep_legacy_snapshots_dir_tolerates_a_missing_directory

### R-MS02T: The seal is stored and loaded

The column is `supervisor_meta.sealed`.

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::the_seal_outlives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/store.rs::the_seal_counts_every_other_row_and_is_written_only_when_none_remain

### R-APPX2: A tab open needs no directory admission

It is sound because a seal happens only when no other row exists, and a tab of the deleted session is serialized by its
lifecycle claim, which the seal holds.

enforced_by: review

### R-G8JK3: The prompt is appended after expansion

The arguments go into the launch shim spec for this create only, so the prompt text is never subject to that expansion
and is not part of the stored launch. A directly integrated agent's initial prompt is not an argument: its runtime sends
it as the first turn over the protocol (R-A6JEC), and it is no part of the stored launch either.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::initial_prompt_is_appended_after_expansion_only_for_its_create

### R-CMJ6R: Custom reporting is stored with the launch

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_positional_report_corrects_to_the_parent_and_restarts_it,
review

### R-SG24V: The named-start fingerprint

Same-fingerprint pending retries restore the transient argv beside the recorded ordinary launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_create_retry_retains_transient_argv_and_fingerprint,
test:crates/farhelm-supervisor/src/service/core.rs::the_persisted_fingerprint_encoding_is_pinned

### R-2VF7V: The replacement launch is in the row before the process starts

It has to be in the row before the new process can report a conversation.

Why: report admission reads the launch's conversation-reporting setting from the row; a startup report judged under the
previous launch's setting would be refused after reporting was turned on, or accepted after it was turned off.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_report_during_a_restart_with_is_judged_by_the_new_reporting_setting,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_restart_with_turning_reporting_off_refuses_its_programs_startup_report,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_named_restart_with_turning_reporting_on_accepts_its_programs_startup_report

### R-JYCGP: The restart test seam

enforced_by: review

### R-ACMZQ: Farhelm as the agent's start hook

Beyond R-H4XZZ (an agent's conversation is identified only from the harness's own explicit, accepted report): Claude
Code's `/clear`, Codex's `/new`, and Muse's `/clear` or `/new` can replace the conversation inside a live process. All
three vendors fire a `SessionStart` hook whose payload carries that id and accept a hook supplied for a single launch
(on the command line, or for Codex in the per-launch profile its command line names, R-46AQ9), so Farhelm passes itself
as that hook (`farhelm internal hook --vendor <adapter>`, which drops its report as a file for the supervisor to apply,
R-NMAB1) and lets the agent state its own identity.

Why: so Resume does not return to the discarded conversation after the agent replaces it inside a live process.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_appends_each_integrated_kinds_own_flags,
test:crates/farhelm-supervisor/src/service/core.rs::a_claude_create_carries_the_hook_flags_into_its_launch_spec

### R-T37C2: Where the hook flags go

Hook expansion reads beyond the placeholder only for R-ESR6G. On start or resume of a command declared as Claude or a
stored Claude agent launch, a literal `--settings` or `--settings=…` before a bare `--` suppresses the hook. For an
agent launch skip `wrapper_prefix_words` before looking for either the option or the delimiter (R-85Y2P). This check
decides nothing about YOLO, agent type or resume.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting

### R-MMHAC: Goose's named restart clears the capture

Beyond R-WZ2W2 (a named Goose Restart with clears the old capture in the relaunch): the clear covers capture, source and
ownership version, in the generation-opening transaction.

Why: a conversation Farhelm started can supply its own saved MCP reporter, but an external conversation may have no
reporter, so keeping the old capture would leave plain Restart aimed at the wrong conversation.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_goose_restart_clears_live_capture_and_restores_it_on_definitive_failure,
test:crates/farhelm-supervisor/src/store.rs::named_relaunch_clears_capture_and_definitive_abort_restores_it

### R-Y1EFX: Other reporter-less named restarts clear too

Beyond R-7ST9B (a named Restart with clears the capture when hooks are off or the reporter cannot be prepared): the
silenced case is decided from the `AgentHooks::silences` seam value the spawn uses.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_restart_clears_capture_when_hooks_silence_the_harness,
test:crates/farhelm-supervisor/src/service/core.rs::named_pi_restart_clears_capture_when_reporter_preparation_fails,
test:crates/farhelm-supervisor/src/service/core.rs::named_omp_restart_clears_capture_when_reporter_preparation_fails

### R-WX9A9: Reporter assets are prepared before the decision

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_pi_restart_clears_capture_when_reporter_preparation_fails,
review

### R-MK6MW: Restoring a cleared capture

Beyond R-WZ2W2: an abort restores the cleared mirror only if its durable restoration succeeded.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_goose_restart_clears_live_capture_and_restores_it_on_definitive_failure,
test:crates/farhelm-supervisor/src/store.rs::named_relaunch_clears_capture_and_definitive_abort_restores_it

### R-JR4XM: Capture never comes from the request

enforced_by: review

### R-0ZB62: Both commands are prepared before the stop

The capture is one `agent_kind::unsaved_conversation_check` accepts. The start command is the executing launch's
(Restart with's replacement when there is one). The pre-stop checks are custom program expansion, a command launch's
placeholder check and the executable-argv rule. R-KFY26 states the fresh start this rule prepares.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::restart_with_starts_the_replacement_when_nothing_was_saved

### R-3NW63: A start command that fails its checks

Such a start command only loses the fresh option: the Restart resumes as it did before the check existed.

enforced_by: review

### R-31KTP: When the saved-or-not choice is made

A prompt saved at the last moment is resumed, and so is a conversation whose first finished turn (R-KFY26) Claude
reported before the old agent was gone: reports still waiting on disk are applied before the choice. Because the check
never refuses, the rule that refusals come before the stop still holds.

Why: once nothing of the old run is left, nothing can create the file, so the answer is final.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_transcript_saved_while_the_old_agent_stops_is_resumed,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_turn_finished_while_the_old_agent_stops_is_resumed,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_finished_turn_still_waiting_on_disk_is_resumed

### R-K0Y45: How the transcript is checked

Beyond R-8DKG3 (Claude's transcript check only tests existence and never refuses): the check cannot make a Restart that
worked before start over.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_transcript_that_is_not_a_file_still_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_after_claude_saved_its_conversation_resumes_it,
review

### R-WEHG3: The relaunch knows which command it runs

The start text is a command launch's. An initial prompt is never stored.

enforced_by: review

### R-XV9Y4: A fresh Claude start clears the capture

The clear covers capture, source and ownership version, and publication gets a cleared in-memory mirror, through the
same relaunch path a named restart's clear uses (R-MMHAC). Every fresh start clears, whether or not the new launch is
known to report: the old capture names a transcript that Farhelm cannot find, and the new run is a different
conversation. Until the new Claude reports its own conversation through the ordinary path, the session has no captured
identity and offers no Restart (R-S249S). A definitive failure before anything spawned restores the old capture with the
old run's outcome; an ambiguous one leaves it cleared, as for a named restart.

Why: a kept capture made each later Restart check the same missing file and start fresh again, so a new run that never
reported lost its turns silently. Clearing only for launches known not to report would miss a run whose hook fails at
runtime, while the new run's report replaces the capture anyway when it does report.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_claude_restart_starts_fresh_until_claude_saves_then_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_fresh_start_that_fails_before_spawning_keeps_the_old_capture

### R-D91AD: What skips the check

A named restart is a Restart with that names a conversation. A Claude capture is a bare ID after a recorded finished
turn (R-KFY26), when its report named no usable path (R-Q3FKG), or when an older build stored it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_finished_turn_resumes_a_conversation_whose_file_is_missing,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_named_restart_runs_its_conversation_whatever_was_saved

### R-2PJ97: No lock across an await in prompt delivery

Why: crossing prompt requests must not wait for each other's relay fences.

enforced_by: review

### R-NNE7T: The capture claim

Why: a pre-publication hook must not wait for its own launcher.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::claude_report_survives_the_former_claim_deadline,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_report_is_answered_while_the_session_lifecycle_claim_is_held,
review

### R-9KS5Z: Where the pin is stored

The column on the session row holds the launch authority separately from the conversation locator. The historical SQL
name and JSON shape are kept for the shared `ReportPin` used by Claude, Codex, Muse, Grok, Antigravity and custom
agents.

Why: a session has only one agent kind, so no migration or vendor tag is needed.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract,
review

### R-DAA2M: The pin column's migration

enforced_by: test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill

### R-ARM0G: One compare-and-swap for pin and conversation

Admission reads the pin under the capture claim and writes it in the same CAS as the conversation, fencing the complete
prior binding and the exact previous pin. The writer takes the replacement ownership version explicitly: Codex and Grok
pass 1, plain-ID positional integrations pass 0. The previous version remains an independent CAS precondition. No
in-memory pin mirror is needed.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::report_pin_replacement_version_is_independent_of_the_prior_cas_version,
test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract

### R-PHNHV: Where Grok finds its reporter

Beyond R-KPPX6 (Grok and Antigravity hook setup is a helm-wide per-agent opt-in): the reporter is found in the agent's
configuration, not on the command line.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-7YANS: Relaunch clears the Muse pin

Beyond R-9V221.

enforced_by: review
