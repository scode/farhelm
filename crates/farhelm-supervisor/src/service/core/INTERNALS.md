# Supervisor lifecycle verbs and report admission: internals

Rules for changing the supervisor's state, its lifecycle verbs, where a launch carries Farhelm's start hook, and
conversation report admission. Most of this file is report admission: the claim, pin and compare-and-swap discipline
every pinned integration shares, then each harness's own corridor and record checks (Codex, Grok, Muse, OMP). The
product promises these implement are in the harness parts and the sessions-restart part; rules here say "Beyond R-..."
where they add to one. Terminals across supervisor restarts are the child module
`crates/farhelm-supervisor/src/service/core/host_handover`.

## Summary

**Tests and startup**

- R-A91E5: Unit tests that need a real terminal run on real hosts (`tests::host_supervisor`); old-terminal tests build
  an earlier release's tmux server by hand.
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
- R-JYCGP: Restart-mechanics tests bind a conversation through `record_conversation_for_test`, which exists only under
  `cfg(test)` and the `test-seams` feature.

**Hook injection**

- R-ACMZQ: Beyond R-H4XZZ, for Claude, Codex and Muse Farhelm passes itself as a per-launch `SessionStart` hook so the
  agent reports its own conversation identity.
- R-T37C2: Beyond R-4Y697, the hook flags go where the launch's `{farhelm_args}` stands; nothing reads the rest of the
  command.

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

**Shared report admission**

- R-NNE7T: Report transactions take a capture-only per-session claim, separate from the lifecycle claim, and read the
  current durable binding under it.
- R-9KS5Z: The shared `ReportPin` lives in the nullable JSON column `codex_report_pin`, apart from the locator; its
  historical name and shape serve every pinned kind.
- R-DAA2M: Schema 31 adds the pin column with NULL for existing rows and no backfill.
- R-ARM0G: Pinned admission writes pin and conversation in one CAS (`Store::admit_pinned_conversation`) fencing the
  prior binding, the prior pin and the prior version (details in detail).
- R-RJK57: A report made before in-memory publication waits on disk and is taken up by the first pass after publication,
  under the ordinary admission rules.
- R-8G7M0: The final relaunch comparison still fences a conversation report that races Restart.

**Codex**

- R-JZY2N: When pin liveness evidence is unavailable, the Codex report is refused and the current binding is kept.
- R-BPFYH: The first admitted selecting Codex report pins its emitter and records every ancestor through the terminal
  root by PID and kernel start token.
- R-MCZ9D: Later Codex reports must come from the pinned emitter and keep the originally stored ancestry (exceptions:
  ancestor correction R-TWJE2, dead-pin release R-5BT5N).
- R-TWJE2: A recorded ancestor's verified record corrects pin and conversation, with a once-per-launch notification
  written in the same transaction that stays unresolved.
- R-BBZDZ: A live Codex launch keeps its stored pin and old-corridor ancestors across an upgrade; an unpinned one can be
  pinned by a nested child, then corrected by the root.
- R-RYXQH: An attributed Codex `SessionStart` with a recognized source selects the conversation.
- R-X0ZC7: A foreground Codex `clear` may install a pending locator before its file exists, withdrawing the discarded
  conversation at once.
- R-RAQ1G: A repeated Codex report keeps an established thread binding; writes compare the generation and the complete
  prior locator, including an absent one.
- R-GPBTV: Restart verifies the Codex file or Grok's required records once before mutating. Missing withdraws (notifying
  only if its CAS wins), inconsistent withdraws silently, an I/O error refuses.

**Grok**

- R-JERF1: Versioned Grok images and resident wrappers can report through the corridor.
- R-56DNJ: Grok commits the shared process pin and the proven locator at ownership version 1 under the capture claim.
- R-X3NJF: An unpinned Grok launch can accept a nested Grok's selection first; a recorded ancestor's next `SessionStart`
  corrects it with a once-per-launch `GrokPinCorrected`.
- R-P5SW6: On ancestor correction the new Grok `SessionStart` keeps its own timestamp and path even if older; ancestor
  enrichment while a child is pinned is acknowledged without changing the selection.
- R-WAVPT: Grok's required records are verified at admission (publishing only the matching generation) and again just
  before Resume, which substitutes the UUID, never a path.
- R-PHNHV: Grok finds its reporter in its own configuration; the per-launch opt-in decides whether the supervisor sets
  up Farhelm's file there.

**Muse**

- R-XEC2N: Muse uses Claude's positional corridor and pinned plain-ID admission, with all its claim, reload, CAS,
  ancestry, dead-pin and liveness rules (list in detail).
- R-RTTE7: Muse is never recognized by executable or install path; arbitrary resident wrapper chains stay admissible.
- R-7YANS: Relaunch clears the Muse pin and an aborted relaunch does not restore it; no Muse-specific store column or
  pin migration exists.
- R-CBRGN: Muse admission and Resume read neither Muse's session files nor its live session index; the callback UUID
  alone fills `resume <uuid>`.

**OMP**

- R-YAMBZ: OMP admission is one explicit branch (`report_omp_conversation`) using the shared claim discipline, a CAS
  over the complete prior binding, and the shared mirror at version 1.
- R-YPM4B: OMP attribution walks to the agent terminal's root process and applies OMP's restrictive corridor over the
  spawn-time installation descriptor (shapes in detail).
- R-QYDYK: Under a `bun x` or npm launch, a readable root process keeps its positional exemption without an
  expected-launcher match.
- R-0EVB8: For an installed `omp` launch or a direct `bun <entry>` launch, any Bun or Node root process that is not the
  reporting runtime refuses, readable or not.
- R-T1EB8: The live runtime argv is re-read through the injection grammar, so a process that exec'd from a TUI launch
  into a utility or print shape refuses.
- R-XM1TZ: OMP admission checks the report's recorded ancestry once, anchored to the current agent terminal's root
  process.
- R-4F8XR: OMP report sources are the asset's four tags, allowlisted at the doorway and re-checked at admission;
  `agent_id` stays a rejection signal (list in detail).
- R-ERRZP: Supported OMP versions are 18.2.4 and 18.2.6, their gate semantics pinned as equal from the pinned sources
  (no runtime probe).
- R-JR88E: Compiled and package-launcher OMP forms have only chain-level shape coverage; live evidence covers the
  Bun-executed entry; the npm/npx patterns do not match live npm's rewritten arguments (known gap).
- R-DZ8TK: Where `sh` is dash, npm's resident `sh -c` link refuses OMP reports, so Restart stays unavailable; the Bash
  exec-away path is untested live (known gap).

**Running-agent prompt delivery (dormant)**

- R-2PJ97: (Dormant) No activity or attachment lock is held across an await, and prompt delivery never takes the
  target's agent-request fence.

## Rules

### R-A91E5: Real hosts in unit tests

Supervisor unit tests that need a real terminal run their sessions on real terminal hosts (`tests::host_supervisor` in
`crates/farhelm-supervisor/src/service/core.rs`). The tests of ending the old (tmux) terminals build an earlier
release's tmux server by hand rather than have the supervisor start one.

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
three vendors fire a `SessionStart` hook whose payload carries that id and accept a hook supplied on the command line
for a single launch, so Farhelm passes itself as that hook (`farhelm internal hook --vendor <adapter>`, which drops its
report as a file for the supervisor to apply, R-NMAB1) and lets the agent state its own identity.

Why: so Resume does not return to the discarded conversation after the agent replaces it inside a live process.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_appends_each_integrated_kinds_own_flags,
test:crates/farhelm-supervisor/src/service/core.rs::a_claude_create_carries_the_hook_flags_into_its_launch_spec

### R-T37C2: Where the hook flags go

Beyond R-4Y697 (the launch's `{farhelm_args}` placeholder): no other part of the command is read.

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

A prompt saved at the last moment is resumed. Because the check never refuses, the rule that refusals come before the
stop still holds.

Why: once nothing of the old run is left, nothing can create the file, so the answer is final.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_transcript_saved_while_the_old_agent_stops_is_resumed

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
known to report: the old capture names a transcript that does not exist (never saved, or removed after real turns), and
the new run is a different conversation. Until the new Claude reports its own conversation through the ordinary path,
the session has no captured identity and offers no Restart (R-S249S). A definitive failure before anything spawned
restores the old capture with the old run's outcome; an ambiguous one leaves it cleared, as for a named restart.

Why: a kept capture made each later Restart check the same missing file and start fresh again, so a new run that never
reported lost its turns silently. Clearing only for launches known not to report would miss a run whose hook fails at
runtime, while the new run's report replaces the capture anyway when it does report.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_claude_restart_starts_fresh_until_claude_saves_then_resumes,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_fresh_start_that_fails_before_spawning_keeps_the_old_capture

### R-D91AD: What skips the check

A named restart is a Restart with that names a conversation.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_named_restart_runs_its_conversation_whatever_was_saved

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

### R-RJK57: Reports before publication wait

The first pass after publication is once the session's published entry holds the agent's terminal. This holds for every
integration's reports, not only Codex's.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::the_capture_pass_mirrors_a_claude_locator_stored_before_publication,
test:crates/farhelm-supervisor/src/service/core.rs::pi_report_before_publication_and_missing_file_refresh_the_offer,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume

### R-8G7M0: The relaunch comparison fences racing reports

enforced_by: review

### R-JZY2N: Unknown pin liveness refuses

enforced_by: review

### R-BPFYH: The first selecting Codex report pins

Beyond R-33R2M.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_second_codex_image_is_recorded_as_an_ancestor,
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain

### R-MCZ9D: Later Codex reports come from the pin

The original stored ancestry is kept rather than replaced with a later snapshot. A recorded ancestor takes precedence
(R-TWJE2), and a proven-dead pin can release for a fresh emitter outside its chain (R-5BT5N).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation

### R-TWJE2: Ancestor correction for Codex

Beyond R-BT2N4 (a recorded ancestor's verified report corrects pin and target, with one notification per launch): the
ancestor's verified record independently selects and corrects both pin and conversation, never inheriting the child's
file or persistent thread. The correction records the Codex correction notification (`CodexPinCorrected`) in the same
transaction as adoption; a notification-write failure rolls back the correction, and reload restores it even if
publication was interrupted.

Why: the notification records the prior mistaken target, so capture does not resolve it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_ancestor_correction_is_verified_and_notified_once,
test:crates/farhelm-supervisor/src/store.rs::report_pin_correction_notification_is_atomic_and_survives_reopen,
test:crates/farhelm/tests/e2e/codex_identity.rs::child_first_codex_capture_corrects_and_resumes_the_parent

### R-BBZDZ: Codex pins across an upgrade

The stored pin keeps the ancestors recorded by the old corridor until it is replaced or the session relaunches. The
root's next verified report can correct a child-first pin and notify.

enforced_by:
test:crates/farhelm/tests/e2e/codex_identity.rs::a_shell_child_can_report_first_until_its_codex_parent_reports, review

### R-RYXQH: Codex `SessionStart` selects

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_fork_reports_capture_and_rotate_like_other_selections

### R-X0ZC7: A Codex `clear` before its file exists

Beyond R-PBPAY (a legitimate reported Codex `/clear` switches identity at once): admission stores the new target as a
pending locator until its exact file exists.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_pending_clear_promotes_only_its_exact_unchanged_transcript,
test:crates/farhelm/tests/e2e/codex_identity.rs::nested_native_codex_reports_cannot_replace_the_foreground_conversation,
review

### R-RAQ1G: Repeated Codex reports and the locator CAS

enforced_by: review

### R-GPBTV: The Codex check at Restart

Beyond R-816JY (the outcomes of Restart's exact-target check): Restart verifies once, before any launch mutation. A
missing file persists withdrawal through the exact-locator and generation CAS and notifies only when that write wins.
Inconsistent metadata withdraws without a notification. An OS read error refuses with a retry message without changing
the binding. Grok uses the same verdict policy for its exact records.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_app_server_transcripts_are_admitted_and_pass_restarts_check,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-JERF1: Grok images and wrappers

enforced_by: review

### R-56DNJ: Grok's ownership version

enforced_by: review

### R-X3NJF: Child-first Grok selections

Beyond R-5JY58 (Grok pins the first admitted reporter; a recorded ancestor's next `SessionStart` replaces a child-first
selection with one notification per launch): an unpinned launch includes one carried across an upgrade, and the
notification is written in the same transaction as the correction.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection,
test:crates/farhelm-supervisor/src/procs.rs::grok_attributes_the_nested_reporter_and_keeps_its_ancestors

### R-P5SW6: Grok ancestor correction and ordering

Beyond R-AZTQ6: the correcting `SessionStart` starts its own selection with its own timestamp and record path, even when
its timestamp is earlier than the displaced child's. Enrichment from an ancestor while a child is pinned is acknowledged
without changing the selection.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection, review

### R-WAVPT: When Grok's records are checked

Beyond R-BJG3D, admission verifies the required records under the shared claim. Farhelm never scans history or derives a
transcript path. It locates only the prescribed companion records relative to the reported path (R-MJ1HM). Restart's
withdrawal, notification and read-error verdicts for that evidence are R-GPBTV's.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::grok_resume_argv_fills_only_the_verified_uuid,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::unified_records_must_agree_on_id_and_root,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::committed_wal_updates_count_without_vendor_writes,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume

### R-PHNHV: Where Grok finds its reporter

Beyond R-KPPX6 (Grok and Antigravity hook setup is a helm-wide per-agent opt-in): the reporter is found in the agent's
configuration, not on the command line.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-XEC2N: Muse shares Claude's admission

Beyond R-9V221 (Muse uses Claude's pin, correction, dead-pin release and relaunch rules): the shared rules include the
capture claim, the authoritative kind and generation reload, the complete-binding-plus-pin CAS, preserved original
ancestors, dead-pin release only outside the full incoming chain, and refusal on unknown liveness.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_refuses_descendants_rivals_and_reused_pids,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_releases_dead_authority_only_outside_its_chain,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_preserves_all_state_on_evidence_validation_and_write_failures,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_corrects_ancestors_once_and_keeps_version_zero_resume

### R-RTTE7: Muse is not recognized by path

Beyond R-4425D (Claude and Muse attribution is positional).

Why: Muse's versioned native executable can disappear when the vendor launcher updates, so recognizing an executable or
install path would make capture depend on vendor layout.

enforced_by:
test:crates/farhelm-supervisor/src/procs.rs::muse_admits_its_hook_below_resident_wrappers_without_image_identification,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_two_level_resident_wrapper_captures_and_resumes_muse

### R-7YANS: Relaunch clears the Muse pin

Beyond R-9V221.

enforced_by: review

### R-CBRGN: Muse reads no vendor records

Beyond R-TS7Y1 (Farhelm never discovers a Muse conversation from its session files or index): the callback UUID fills
`resume <uuid>` under the pin contract.

Why: no same-process hazard requiring an exact-record check was established.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::muse_reporting_keeps_plain_ids_and_historical_launch_contracts,
review

### R-YAMBZ: The OMP admission branch

Beyond R-C75GB (OMP captures admitted under the proof carry version 1).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_parent_report_admits_version_1_with_resume

### R-YPM4B: The OMP corridor

The installation descriptor is the one the durable launch argv selects, classified at spawn and retained with the
generation's provenance; it is never re-derived from the resume template. Corridor shapes:

- `Oj`: the selected Bun running the selected bundle dist/cli.js or source-tree src/cli.ts, with entry spellings
  resolved through symlinks because the installed `omp` command is one;
- `Ob`: the compiled target with TUI grammar;
- `L`: an exact `bun x`/`bunx` or expanded npm/npx argument pattern above the runtime, Bun-resulting only;
- `S`: a known transparent `sh -c 'exec <runtime>'` trampoline, or an exec'd-away shell that leaves no link.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::an_installed_omp_runtime_with_a_direct_hook_child_is_admitted,
test:crates/farhelm-supervisor/src/procs.rs::a_compiled_omp_target_with_tui_argv_is_admitted,
test:crates/farhelm-supervisor/src/procs.rs::an_entry_spelling_through_a_symlink_resolves_to_the_bundle,
test:crates/farhelm-supervisor/src/procs.rs::a_same_named_entry_outside_the_bundle_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::an_npx_positional_package_is_admitted,
test:crates/farhelm-supervisor/src/service/core.rs::omp_launch_provenance_skips_a_structured_wrapper_prefix

### R-QYDYK: npm launches keep the root exemption

Why: npm rewrites its process arguments, so requiring the match would refuse real launchers.

enforced_by: review

### R-0EVB8: Launches with no launcher at the root

An installed `omp` launch has no launcher at its terminal's root. A direct `bun <entry>` launch is classified separately
from `bun x` and likewise has none.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_launcher_above_an_installed_omp_launch_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::a_direct_bun_launch_refuses_an_unmatched_bun_pane_above_a_nested_omp,
test:crates/farhelm-supervisor/src/procs.rs::every_omp_launch_refuses_an_unreadable_runtime_pane

### R-T1EB8: The live OMP argv is re-read

The grammar is the one the extension injection uses, applied at admission.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_runtime_execd_into_print_shape_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::a_runtime_execd_into_a_utility_command_is_refused

### R-XM1TZ: One ancestry check per OMP report

enforced_by: review

### R-4F8XR: OMP report sources

The tags are `session_start`, `session_switch` (with its opaque upstream reason), `session_branch` and `agent_end`.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/omp.rs::the_omp_transition_vocabulary_is_the_four_subscribed_tags,
test:crates/farhelm-supervisor/src/service/core.rs::omp_unknown_transition_is_refused_before_any_evidence

### R-ERRZP: Supported OMP versions

The equality of the two versions' gate semantics is a static claim, verified by reading the pinned sources.

enforced_by: review

### R-JR88E: OMP test coverage

When the intermediate shell execs away and npm is the readable root, R-QYDYK allows that root without an npm/npx pattern
match. That path has no live evidence (R-DZ8TK).

enforced_by: review

### R-DZ8TK: OMP under dash

Beyond R-JJ44G and R-D3WQT (where `sh` is dash, an npm launch runs without capture or Restart): on Debian, Ubuntu and
other Linux systems whose `sh` is dash, npm's resident non-exec `sh -c` link is an unclassified intermediary: the agent
runs, but its conversation reports are refused and Restart stays unavailable. Bash can exec that shell away, leaving npm
as the root process whose readable arguments need no launcher match; this path is untested live, including on macOS.
Node execution and unknown wrapper shapes remain refused, as `website/src/content/docs/docs/agents/omp.md` tells users.

enforced_by: review

### R-2PJ97: No lock across an await in prompt delivery

Why: crossing prompt requests must not wait for each other's relay fences.

enforced_by: review
