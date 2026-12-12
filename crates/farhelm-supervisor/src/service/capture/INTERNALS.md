# Conversation capture: internals

Rules for changing conversation capture: how capture state is reconciled, how a report's process chain is attributed,
the five admission steps, the provenance columns, how report files are drained, how the hook is injected into a launch,
and the instructions pointer that rides on it. Per-harness facts that change whether a product promise holds are in the
harness parts; the facts below are how this module implements them.

## Summary

**Capture state and reconciliation**

- R-ABQ1B: A session's in-memory capture state holds either no identity or one stored identity with its ownership
  version.
- R-6GQX1: Beyond R-SMPC8, reload preserves historical identities regardless of source, without re-verifying old scan
  locators.
- R-JX26X: Each capture refresh takes the per-session capture claim before reloading the durable row into its mirror,
  and verifies no Codex transcript or Grok records.
- R-FSB7V: The ticker, startup, reload and decision-time Restart run capture reconciliation without a global lock; the
  ticker skips a busy capture claim, Restart waits for it.
- R-T83JT: List and rename replies read reconciled state: one terminal-state read for exits and tabs, but no capture,
  launch-artifact reads, cleanup or outcome writes.
- R-A17EG: Resume readiness, launch-error classification and notification resolution may lag one two-second tick; the
  exit wake does not sweep already-stopped sessions (accepted).
- R-ZPERG: Unreadable launch evidence is logged and retried by the ticker without failing lists; found but uncommitted
  launch errors stay in generation-local memory.
- R-SK8MN: Negative launch-sentinel and preparation reads settle for a generation only after a durable outcome plus a
  seen exit, or proof that the launch's boot ended (exceptions in detail).
- R-P3SAJ: Boot-ended proof (schema 30) is recorded in the boot-change transaction and restored on same-boot reloads;
  older rows default to unknown and new launches clear it.
- R-QR0JJ: Rename shares the launch-read settlement latches; a relaunch and a supervisor reload read again.
- R-50SVQ: Launch error artifacts are cleaned once, after accepted-create evidence is preserved and removed; failed
  cleanup is retried.
- R-0NA9G: Report-backed identities keep refreshing under the capture claim after the agent stops.

**Silent-hook warning mechanics**

- R-F0RZ4: An Enter while the latest reading is `Waiting` answers a dialog and does not start the clock; with no reading
  or no dedicated reader, the plain Enter rule applies (accepted gap in detail).
- R-X039V: The spawn durably records whether the launch received the hook in argv or verified its persistent setup
  (R-1A9YK) before the agent's terminal host starts, fenced by launch generation.
- R-Q9024: A new spawn records its hook decision in `launch_hooked` before the agent's terminal starts; a relaunch
  clears it, and a pending-create retry records a fresh unhooked decision first.
- R-V4F5W: No hook clock or diagnostic latch is persisted in the supervisor database.
- R-WH73Z: Beyond R-C7QWK, the shim publishes a private `.handoff` marker right before exec, and the input path uses the
  proof from before each frame to arm the timer.
- R-6BER8: A failed exec clears the handoff marker, a known startup Error suppresses the warning, a retaken create
  clears it, and settled Error cleanup, Delete and the startup sweep retire it (accepted gap in detail).
- R-MTD4G: Create and Restart record that a handoff marker is expected; rows from before that default to expecting none
  and can still be timed, while rows from before the hook flag default unhooked and stay unchecked.
- R-KR6HV: Beyond R-4JYT3, a launch with Resume off still takes part in the tripwire's diagnostic log and can report a
  conversation.
- R-1A9YK: A successful Grok or Antigravity hook-file setup arms the silent-hook diagnostic even though the launch adds
  no reporter arguments.

**Process attribution**

- R-24QZG: New agent attribution uses position plus a durable process pin: the first process above the reporter past
  narrow hook trampolines, stopping at the terminal root.
- R-S5SEF: Claude, Codex, Muse, Grok and Antigravity use default positional attribution. Grok also needs proof of
  backend ownership. Custom agents use their own reporter and trampoline.
- R-VRGQ8: An executable-name or launch-shape attribution rule is added only when recorded evidence shows position plus
  pin cannot tell the case apart.
- R-SX2Z1: OMP is the launch-shape exception: its recorded launch descriptor and the corridor tell the launched runtime
  from a nested interactive OMP.
- R-617YW: If the parent's report is lost, a child can become the first pinned emitter; the recorded parent's next
  report can correct the pin and the Restart target (accepted).
- R-Q7821: A dead pin releases for a fresh emitter only when the incoming chain omits it, ancestor correction aside.
  Codex accepts a shell there. Grok still needs proof of backend ownership.
- R-GXVKN: Beyond R-4425D, Claude's emitter is the first process above the hook's narrow `sh -c` trampolines, at any
  depth below the terminal root; every process above it is a correction ancestor.
- R-HAQ7A: Beyond R-KG3RV, a recorded ancestor overrides liveness and corrects Claude's pin and ID, recording
  `ClaudePinCorrected` once per launch in the same transaction; it stays unresolved.
- R-RAMF6: Beyond R-VFKDN, Antigravity shares positional attribution, the version-0 pin and ancestor correction with
  Claude and Muse, recording `AntigravityPinCorrected` once per launch.
- R-NEACN: Beyond R-JCVYT, Antigravity admission requires the reported transcript's bounded first record to be
  `source: USER_EXPLICIT`, `type: USER_INPUT`; otherwise the report is refused.
- R-Z5C7S: Refused Antigravity Stop reports settle quietly, and a later verified Stop can establish the capture.
- R-ZVCKY: The Antigravity transcript check applies only to incoming reports; stored captures stay plain IDs that
  Restart uses without rereading the transcript.

**Admission**

- R-BT97N: Report admission runs five ordered steps: cheap gating, the capture claim plus reload, chain proofs, one
  atomic compare-and-swap commit, then the mirror (list in detail).
- R-3ZMF0: A report rejected at any step before the write changes nothing durable, in memory, pending or offered.
- R-SV9JJ: Refresh and report-only passes take the same claim and reload with the row's version, so memory-derived
  offers use the same gate; a rejected report never withdraws readiness.
- R-QV0F7: Restart verification and lifecycle resets keep their durable generation and binding fences and do not all
  take the capture claim.
- R-E88T9: The report capture claim has no time limit; a slow wait is only logged.
- R-KT7XW: The discriminator gate applies to every kind; attribution checks apply to all but Goose and Pi; new framework
  entry points default to deny.
- R-HT2Y6: Claude admission runs under the shared capture claim, reloads the complete binding and pin before
  attribution, and commits both in one compare-and-swap.
- R-RS8MN: There is no general report epoch: only Grok's locator carries a selection timestamp, and OMP uses serial
  cancellation fences.

**Provenance columns**

- R-WY4BR: `capture_ownership_version` is 0 for every capture not proven under the ownership contract; only the
  authoritative admission transaction writes 1.
- R-7BV4B: Relaunch keeps or clears the capture and its provenance together; the restart claim compares the version too,
  so a provenance change invalidates a stale claim.
- R-7GN8N: `omp_reporter_asset` records the reporter asset a launch installed, written before spawn and fenced by
  generation, so no report precedes its provenance.
- R-4AXTV: `omp_launch_program` records the program the launch's argv started, so admission classifies the current
  launch, not the resume template.
- R-SE84V: OMP admission requires the marker to name the current binary's asset with its bytes re-verified; older rows
  fail closed and have Restart unavailable until a proven report; changing the asset is a retirement (R-NE68J).

**Draining report files**

- R-VCBN1: The supervisor applies waiting reports on file-watch events and at the start of every reconciliation pass,
  and does nothing while it is not recording.
- R-BD3SZ: A drain takes a slot by renaming it to a private name, checks the report's basics, anchors its chain at the
  current terminal root, then runs the five-step admission.
- R-ARERC: Settled reports are deleted; unreadable, `Internal`-refused or generation-raced ones are put back unless the
  slot was refilled, ending that session's pass; anchor mismatches are discarded.
- R-BDF3S: Report drains never overlap. Each drain first puts back slots a previous supervisor left taken, unless
  refilled. A pass that finds a drain running skips draining, but Restart waits and drains again, and the watch task
  waits for the drain lock.
- R-RGS9M: Every settled report leaves an `acked` or `refused` verdict line in the session's hook log; an ack says
  `committed gen=<generation>` or `ignored`.
- R-J0BZH: Delete removes the session's report directory, and a pass removes one whose session does not exist.
- R-QYMQ0: The supervisor creates the report root with mode 0700 before attaching notify's recursive watcher.
- R-1V55S: A watch setup or backend failure logs once and disables the watch for that supervisor's lifetime; periodic
  pickup continues unchanged.

**Hook injection**

- R-ACMZQ: Beyond R-H4XZZ, for Claude, Codex and Muse Farhelm passes itself as a per-launch `SessionStart` hook so the
  agent reports its own conversation identity.
- R-YD5T9: Hook injection shapes: Claude `--settings`, Codex trust-bypass `-c` flags after `--no-daemon`, Muse
  `-c hooks=<JSON>` (list in detail).
- R-T37C2: Beyond R-4Y697, the hook flags go where the launch's `{farhelm_args}` stands; nothing reads the rest of the
  command.
- R-KRQ5X: Legacy sessions from before launch kinds keep the old appended injection and skip it, with a logged reason,
  for conflicting argv shapes (list in detail).
- R-TNYV2: The per-launch hook-trust bypass is accepted only until hook installation becomes an explicit, user-accepted
  step; then launches stop passing it.
- R-W4C4Z: Claude's, Codex's and Muse's Stop hooks carry no instructions announcement; only SessionStart adds it.
- R-QGPGP: `FARHELM_AGENT_HOOKS`, read once at supervisor start, turns hook injection and Grok and Antigravity hook-file
  setup on for all kinds (`all`, unset or empty), none (`none`) or only the listed kinds.

**The instructions pointer**

- R-8WV94: Beyond R-ANJE2, with `--announce` the start hook prints its one pointer line after writing its report.
- R-36P1Z: There is no Codex fallback for the pointer: no file under the state directory and no
  `model_instructions_file` or `instructions` override.
- R-FK6ZG: Muse gets the same `--announce` pointer line through SessionStart stdout, with no delivery overlay; its Stop
  command omits `--announce`.
- R-X04V0: The pointer is one short ASCII line and must not start with `{` and end with `}`.
- R-E8CAF: Extra instructions are delivered only beside the pointer and only at start, per agent (list in detail);
  nothing extra is written to disk.
- R-0HP9G: The full instructions print only on demand through `farhelm agent instructions`, whose verb list is generated
  from the binary's clap definition.
- R-4YEEQ: Beyond R-035YF, `FARHELM_AGENT_INSTRUCTIONS` (`on` by default, also when unset or empty; `off`) is read once
  at supervisor start and carried as a seam value.
- R-T4TAR: Beyond R-V10HW, the hooks switch and the instructions switch stay separate; any skip that suppresses
  injection also suppresses the pointer.

## Rules

### R-ABQ1B: In-memory capture state

New identities come only from accepted reports (R-H4XZZ).

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::only_another_identity_can_replace_a_stored_identity,
review

### R-6GQX1: Reload keeps historical identities

Beyond R-SMPC8 (earlier identities stay recorded, with old Grok use subject to its compatibility check), reload does not
re-verify old scan locators.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::reload_preserves_identities_regardless_of_source

### R-JX26X: A refresh reloads under the claim

Beyond R-4D6R9 (capture passes use an admitted Codex transcript's or Grok conversation's stored binding without reading
the files): the refresh takes the per-session capture claim first.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::periodic_refresh_skips_a_capture_claim_held_by_report_admission,
review

### R-FSB7V: Who reconciles, and the busy claim

There is no global pass lock and no coalescing. A session the ticker skipped is caught on a later tick.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::periodic_refresh_skips_a_capture_claim_held_by_report_admission,
review

### R-T83JT: Replies read reconciled state

enforced_by:
test:crates/farhelm/tests/e2e/session_rename.rs::a_rename_reply_reports_the_launch_sentinel_error_a_list_would,
test:crates/farhelm-supervisor/src/service/handlers.rs::session_info_reads_cached_error_without_capture_or_cleanup,
review

### R-A17EG: One tick of lag

The tick is nominally two seconds. The terminal-exit wake commits newly exited agent terminals.

enforced_by: review

### R-ZPERG: Unreadable launch evidence

enforced_by:
test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::a_corrupt_sentinel_defers_reconciliation_but_lists_succeed,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_wake_caches_uncommitted_launch_errors_without_sweeping_reports

### R-SK8MN: When negative launch reads settle

Settling means the read stops being repeated for that generation. A same-boot absence of the agent's terminal without
boot-ended proof keeps retrying. Read errors, uncommitted failures and observers without recording authority never
settle reads.

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::settled_launch_reads_stop_until_supervisor_reload,
test:crates/farhelm-supervisor/src/service/ticker.rs::unsettled_launch_reads_keep_discovering_late_failures,
test:crates/farhelm-supervisor/src/service/ticker.rs::boot_interrupted_launch_reads_settle_without_a_terminal

### R-P3SAJ: Boot-ended proof

Schema 30 records the proof (`launch_boot_ended`) for all retained launches in the boot-change transaction, without
altering already-ended outcomes, and restores it on later same-boot supervisor reloads. A definitively aborted restart
restores it with the prior external run's facts under the advanced generation.

Accepted gap: a reboot that an older supervisor already consumed cannot be reconstructed, so older rows default to
unknown.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::launch_boot_finality_migration_preserves_unknown_rows,
test:crates/farhelm-supervisor/src/store.rs::launch_boot_finality_resets_on_relaunch_and_restores_on_abort,
test:crates/farhelm-supervisor/src/service/core.rs::aborted_restart_republishes_prior_launch_boot_finality,
test:crates/farhelm-supervisor/src/service/ticker.rs::pre_reboot_exited_launch_reads_settle_across_supervisor_restarts

### R-QR0JJ: Rename and the latches

enforced_by: test:crates/farhelm-supervisor/src/service/ticker.rs::settled_launch_reads_stop_until_supervisor_reload,
review

### R-50SVQ: Cleaning error artifacts

enforced_by:
test:crates/farhelm-supervisor/src/service/ticker.rs::error_cleanup_retries_failures_then_stops_after_success,
test:crates/farhelm-supervisor/src/service/core.rs::failed_error_settlement_retains_sentinel_until_retry

### R-0NA9G: Refreshing after the agent stops

Why: accepted reports and decision-time Restart can change the row after the agent stops.

enforced_by: review

### R-F0RZ4: Dialog Enters

Beyond R-C7QWK: an Enter while the latest screen reading before delivery is `Waiting` answers a recognized dialog and
does not start the clock. No capture runs on the input path.

Accepted gap: an outdated waiting reading can defer the clock to the next Enter.

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::a_dialog_enter_waits_for_the_next_prompt_enter,
test:crates/farhelm-supervisor/src/service/capture.rs::an_enter_before_the_first_screen_sample_starts_the_clock

### R-X039V: The hook decision is recorded before spawn

The record is `launch_hooked` (R-Q9024).

enforced_by: test:crates/farhelm-supervisor/src/store.rs::launch_hook_policy_is_fenced_and_reset_on_relaunch

### R-Q9024: Writing `launch_hooked`

`launch_hooked` records whether the launch received the hook in argv or verified its persistent setup (R-1A9YK). It is
the silent-hook warning's evidence.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::launch_hook_policy_is_fenced_and_reset_on_relaunch,
test:crates/farhelm-supervisor/src/store.rs::a_create_retry_rewrites_its_launch_hook_policy

### R-V4F5W: The clock stays in memory

Only the hook decision is persisted. The clock's anchor is an in-memory monotonic instant.

enforced_by: review

### R-WH73Z: The handoff marker

Beyond R-C7QWK (lines typed during checkout preparation leave the timer idle): the shim publishes the private `.handoff`
file for that generation immediately before exec, after checkout preparation, directory entry and the Claude trust edit.
The input path checks for the marker before queueing input, outside the shared attachment lock, caches the proof for
that launch, and decides from the proof it had before the frame.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::a_preparation_enter_stays_quiet_until_a_later_agent_enter

### R-6BER8: The handoff marker's lifetime

A retaken create clears the marker before reusing its generation. Settled Error cleanup, Delete and startup sweeping
retire it with the rest of the shim's evidence.

Accepted gap: if the shim cannot write an otherwise absent marker, the launch proceeds with the warning unarmed.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::exec_failure_after_handoff_suppresses_the_hook_warning, review

### R-MTD4G: Older rows and the marker

Beyond R-AX2Y8 (launches stored before this behavior stay unchecked): earlier session rows default to expecting no
marker, so a supervisor that picks one up can still time a hooked launch with the older shim. Reload also restores
whether the launch received the hook; rows from before that hook flag default unhooked and get no silent-hook warning.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::handoff_migration_keeps_older_hooked_launches_eligible,
test:crates/farhelm-supervisor/src/store.rs::launch_hook_migration_keeps_preexisting_launches_unhooked,
test:crates/farhelm-supervisor/src/service/capture.rs::a_reloaded_current_launch_still_waits_for_handoff

### R-KR6HV: Resume off and the tripwire

R-4JYT3: a missing report cannot take away Restart from a launch whose Resume is already off. In the code,
`notify_hook_silent` requires a resume command in the launch snapshot.

enforced_by: review

### R-1A9YK: Persistent hook files arm the warning

R-FYSQJ starts the timer for Grok and Antigravity only when Farhelm verified its own hook files for that launch; beyond
it, a successful setup counts as that verification although the launch carries no reporter arguments.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_arms_the_launch_before_spawn

### R-24QZG: Position plus pin

Start at the reporter's parent and skip only narrow shell trampolines that directly run the hook; take the first process
left in the chain. The terminal root ends the search even if it resembles a trampoline. The first admitted report pins
the emitter and records its ancestors through the root. Later reports can keep that binding from the same emitter or
correct it from a recorded ancestor according to the vendor's record and event policy.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::claude_stops_skipping_trampolines_at_the_pane_anchor,
test:crates/farhelm-supervisor/src/procs.rs::claude_attributes_a_shelled_out_child_and_every_ancestor,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_refuses_descendants_rivals_and_reused_pids

### R-S5SEF: Which kinds use it

Grok requires proof of backend ownership on the emitter (R-ZWC3B). Custom agents use the rule with their own reporter
command and its five-argument shell trampoline in place of the hook invocation and hook trampoline.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::grok_requires_no_leader_before_the_option_boundary,
test:crates/farhelm-supervisor/src/procs.rs::grok_build_requires_both_option_sets_on_their_own_processes,
test:crates/farhelm-supervisor/src/procs.rs::custom_reporter_uses_only_its_documented_positional_trampoline,
test:crates/farhelm-supervisor/src/procs.rs::muse_admits_its_hook_below_resident_wrappers_without_image_identification

### R-VRGQ8: Evidence before special cases

enforced_by: review

### R-SX2Z1: OMP's launch-shape proof

OMP's extension's TUI context check excludes delegated callbacks inside the same process, but a second interactive OMP
can pass that check and report first under positional attribution. The OMP ownership proof is R-YAMBZ.

Why: positional attribution alone would let that nested OMP report first.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_nested_omp_runtime_is_refused

### R-617YW: A child first

In a live Grok session carried across an upgrade with an older conversation and no pin, a nested Grok's newer
`SessionStart` can replace that conversation. The recorded parent's next `SessionStart` can correct the choice and the
Restart target.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection,
test:crates/farhelm/tests/e2e/codex_identity.rs::a_shell_child_can_report_first_until_its_codex_parent_reports

### R-Q7821: Releasing a dead pin

A short-lived emitter can leave a pin that is already dead on the next report. A recorded ancestor can still correct the
choice according to the vendor's event rules. Grok requires the emitter's own proof of backend ownership even when the
process will exit after the hook.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_pin_blocks_rivals_and_releases_only_outside_a_dead_chain,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_releases_dead_authority_only_outside_its_chain,
test:crates/farhelm-supervisor/src/procs.rs::grok_build_requires_both_option_sets_on_their_own_processes,
test:crates/farhelm-supervisor/src/procs.rs::grok_requires_the_emitters_own_backend_evidence

### R-GXVKN: Claude's emitter

Beyond R-4425D (Claude's positional attribution): the chain is the report's anchored chain
(`procs::positional_corridor`); the anchor itself ends the search.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::claude_attributes_a_shelled_out_child_and_every_ancestor,
test:crates/farhelm-supervisor/src/procs.rs::claude_stops_skipping_trampolines_at_the_pane_anchor

### R-HAQ7A: Claude's ancestor correction

Beyond R-KG3RV (Claude's ancestor-report correction): a notification-write failure rolls the correction back; reload
restores a committed correction even if publication was interrupted. Like `CodexPinCorrected`, it remains unresolved
because it records the earlier mistaken target.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_preserves_all_state_on_evidence_validation_and_write_failures

### R-RAMF6: Antigravity's attribution

Beyond R-VFKDN (the ancestor-correction notification): Antigravity's correction notification is
`AntigravityPinCorrected`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::antigravity_pin_corrects_ancestors_once_and_keeps_version_zero_resume

### R-NEACN: Antigravity's transcript check

Beyond R-JCVYT (Antigravity admission reads only the first record of the transcript the callback names): under the
capture claim and before committing any pin or identity change, admission reads the bounded first record of the reported
absolute transcript path. A missing, unreadable, unrecognized or over-64-KiB first record refuses the report.

Why: a process pin alone cannot tell Antigravity's main conversation from a child sharing its process.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::antigravity_manual_hook_captures_and_restart_passes_the_conversation

### R-Z5C7S: Refused Antigravity Stops

Quietly means without a notification.

enforced_by: review

### R-ZVCKY: The transcript check is for incoming reports

enforced_by: review

### R-BT97N: The five admission steps

1. Cheap envelope, kind and generation gating with no vendor I/O: the report file's discriminator check re-applied
   against the fenced resolution, plus raw event, source and agent-identity validation before diagnostic sanitation.
2. The capture claim (one shared session-keyed `capture_locks` registry for report admission and readiness refresh,
   never the lifecycle claim; R-E88T9) and a reload comparing kind, generation and the complete prior binding.
3. The mutation-free runtime and vendor-root proofs over the recorded chain. Evidence recorded when the report was made
   cannot change during verification, so there is no repeat walk.
4. The atomic generation-plus-complete-binding compare-and-swap committing identity, locator, provenance, source and the
   readiness reset, and for pinned kinds the replacement pin and any correction notification, together, with the exact
   prior pin as an additional fence.
5. The mirror of only the committed result into the matching current-generation entry under the same claim.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::admitting_a_proven_binding_commits_version_atomically_with_cas, review

### R-3ZMF0: Rejection changes nothing

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_preserves_all_state_on_evidence_validation_and_write_failures,
test:crates/farhelm-supervisor/src/service/core.rs::a_codex_report_without_an_owned_pane_changes_nothing

### R-SV9JJ: Passes share the gate

The row's version is carried beside the identity, so the gate needs no second lookup.

enforced_by:
test:crates/farhelm-supervisor/src/service/capture.rs::periodic_refresh_skips_a_capture_claim_held_by_report_admission,
review

### R-QV0F7: Restart and resets keep their own fences

enforced_by: test:crates/farhelm-supervisor/src/store.rs::a_capture_landing_mid_restart_refuses_the_generation, review

### R-E88T9: No time limit on the claim

Why: every operation under the claim is local and no hook waits on it.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::claude_report_survives_the_former_claim_deadline,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_survives_the_former_claim_deadline

### R-KT7XW: Which checks apply to which kind

The discriminator gate is envelope, migrated for every kind together. Attribution checks apply to Claude, Codex, Muse,
Grok, OMP, Antigravity and custom agents. Goose and Pi retain their existing acceptance behind the discriminator gate.

enforced_by: review

### R-HT2Y6: Claude admission

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_preserves_all_state_on_evidence_validation_and_write_failures,
review

### R-RS8MN: No general report epoch

No other kind inherits Grok's selection-timestamp ordering rule, and OMP's fences are not cross-reporter chronology.

enforced_by: review

### R-WY4BR: The ownership version column

Migration 20 adds `capture_ownership_version` (`INTEGER NOT NULL DEFAULT 0`, identical in fresh DDL and `ALTER`, tables
kept `STRICT`). 0 means not established under the ownership contract, which is every historical capture. The admission
transaction writes 1 only for the kind whose proof ran.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::migration_20_lands_ownership_provenance_at_zero_for_old_rows,
test:crates/farhelm-supervisor/src/store.rs::admitting_a_proven_binding_commits_version_atomically_with_cas

### R-7BV4B: Relaunch and provenance

A relaunch that resumes keeps the capture. One that runs Claude's start command because the transcript file Claude
reported is missing (R-KFY26) clears it with its provenance (R-XV9Y4), as a named restart's clear does.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::relaunch_preserves_capture_and_provenance_together,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_before_claude_saved_anything_runs_the_start_command

### R-7GN8N: The OMP reporter asset column

Migration 21 adds `omp_reporter_asset` (nullable `TEXT`, identical in fresh DDL and `ALTER`): the gated reporter asset's
file name as installed by the session's current launch, written after the launch spec publishes and before its terminal
host can start anything, from the one place that decides injection.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_launch_provenance_is_published_before_the_host_start_returns

### R-4AXTV: The OMP launch program column

Migration 22 adds `omp_launch_program` the same way (nullable, written before spawn, fenced by generation), kept beside
the marker. The resume template is a future resume's command.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_shell_launch_program_refuses_despite_an_omp_resume_template,
test:crates/farhelm-supervisor/src/service/core.rs::omp_direct_launch_with_a_shell_resume_template_still_admits

### R-SE84V: OMP admission and older rows

Rows from before migration 21 adopt `NULL` and fail closed. OMP takes no Codex-style exception: every older OMP row has
Restart unavailable (`not_captured`) until its first proven report.

Changing the asset breaks reporting for every OMP session already running, so such a change is a retirement surfaced as
R-NE68J requires (`SHARED/running-sessions.md`).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_for_a_launch_without_provenance_fails_closed

### R-VCBN1: When reports are applied

The watch is recursive, and the reconciliation passes (`capture_now`) are the two-second ticker, startup, reload and
Restart.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::watch_applies_first_report_before_a_long_ticker_interval,
review

### R-BD3SZ: Taking and checking a report

Renaming the slot to a private name means a hook refilling the slot meanwhile is not deleted with it. The basic checks
are the vendor naming the session's durable kind, the conversation's size bound, the sub-agent marker, and each vendor's
source vocabulary. Admission is R-BT97N.

enforced_by: test:crates/farhelm-supervisor/src/service/report_files.rs::a_pass_takes_every_slot_before_applying_any,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_reported_source_is_bounded_and_stripped_of_control_characters,
test:crates/farhelm-supervisor/src/service/core.rs::a_report_anchored_at_an_earlier_generation_is_refused

### R-ARERC: Settled and put-back reports

An `Internal` refusal is a store or terminal host that could not be read. A report put back while its slot was refilled
loses to the newer report. An ended terminal host can still supply its retained child anchor for a report from that
launch; a missing or unavailable terminal or child anchor gives the retryable `Internal` result.

enforced_by:
test:crates/farhelm-supervisor/src/service/report_files.rs::a_retried_report_returns_to_its_slot_unless_a_newer_one_arrived,
test:crates/farhelm-supervisor/src/service/report_files.rs::an_unreadable_file_is_kept_but_an_invalid_one_is_not,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_report_from_an_earlier_launch_is_discarded

### R-BDF3S: Drains never overlap

A taken slot found at the start of a drain belongs to a supervisor that died mid-drain and is put back. A pass skips
draining rather than waiting behind a slow admission. The watch task waits so an event is never lost to a drain already
running.

Why: Restart waits because a report waiting on disk may name the conversation it is about to resume, and after the
relaunch that report would be discarded as the old launch's.

enforced_by:
test:crates/farhelm-supervisor/src/service/report_files.rs::restart_waits_for_a_running_drain_and_a_listing_does_not,
test:crates/farhelm-supervisor/src/service/report_files.rs::leftovers_are_recovered_and_fresh_temporaries_left_alone,
test:crates/farhelm-supervisor/src/service/report_watch.rs::event_during_a_drain_keeps_another_pass_owed

### R-RGS9M: Verdict lines in the hook log

The verdict sits beside the hook's own `written` line: `acked`, or `refused` with the error kind and reason. An
acknowledgment has a tab-delimited suffix: `committed gen=<generation>` follows the fenced write; `ignored` means
admission left the binding untouched. An `acked` Stop can be ignored when the emitter is subordinate or the reported
identity is already ready.

enforced_by:
test:crates/farhelm-supervisor/src/hook_report.rs::hook_log_separates_committed_ignored_and_historical_acknowledgments,
test:crates/farhelm-supervisor/src/hook_report.rs::hook_log_admission_requires_the_supervisors_typed_suffix

### R-J0BZH: Removing report directories

A hook racing the delete can recreate the directory, which is why a pass removes it.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::deleting_a_session_removes_its_conversation_hook_trace,
review

### R-QYMQ0: The report root and its watcher

The watcher is inotify on Linux and notify's default FSEvents backend on macOS.

enforced_by:
test:crates/farhelm-supervisor/src/service/report_watch.rs::first_new_directory_is_drained_and_root_is_private

### R-1V55S: A failed watch

enforced_by: test:crates/farhelm-supervisor/src/service/report_watch.rs::creation_failure_leaves_periodic_drain_usable

### R-ACMZQ: Farhelm as the agent's start hook

Beyond R-H4XZZ (an agent's conversation is identified only from the harness's own explicit, accepted report): Claude
Code's `/clear`, Codex's `/new`, and Muse's `/clear` or `/new` can replace the conversation inside a live process. All
three vendors fire a `SessionStart` hook whose payload carries that id and accept a hook supplied on the command line
for a single launch, so Farhelm passes itself as that hook (`farhelm internal hook --vendor <adapter>`, which drops its
report as a file for the supervisor to apply, R-NMAB1) and lets the agent state its own identity.

Why: so Resume does not return to the discarded conversation after the agent replaces it inside a live process.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_appends_each_integrated_kinds_own_flags,
test:crates/farhelm-supervisor/src/service/core.rs::a_claude_create_carries_the_hook_flags_into_its_launch_spec

### R-YD5T9: Injection shapes

- Claude takes `SessionStart` and `Stop` entries in `--settings <json>`, each with a 60-second timeout.
- Codex takes `--dangerously-bypass-hook-trust -c features.hooks=true -c hooks.SessionStart=… -c hooks.Stop=…`, after
  the independent `--no-daemon` argument (R-ZW5KV).
- Muse takes `-c hooks=<JSON>` with Claude-shaped command arrays for `SessionStart` and `Stop`, each with a 60-second
  timeout.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_appends_each_integrated_kinds_own_flags,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_hook_argv_roundtrips_json_and_shell_quoting,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision

### R-T37C2: Where the hook flags go

Beyond R-4Y697 (the launch's `{farhelm_args}` placeholder): no other part of the command is read.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting

### R-KRQ5X: Legacy sessions

Only a legacy session, from before launch kinds, still gets the previous release's injection, appended after its argv.
For these invocation shapes, injection is skipped with a logged reason rather than made to work, and the launch runs
with its original argv:

- an argv that already carries `--settings` (Claude honors only the last one, so injecting ours would silently drop the
  user's);
- an argv already steering Codex's own hook configuration (a second bypass flag risks a rejected command line, and the
  `hooks.`/`features.hooks` tables are the user's once they touch them);
- an argv already configuring Muse's `hooks` or `hooks.*` through `-c` (those settings belong to the user);
- for any of these vendors, an argv containing a bare `--` (the injected flags would become prompt text).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_yields_to_a_users_own_settings_flag_on_claude_only,
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_yields_to_an_invocation_that_already_configures_codex_hooks,
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_refuses_an_invocation_containing_a_bare_double_dash,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_legacy_injection_preserves_user_hook_overrides

### R-TNYV2: The trust bypass is temporary

The explicit step tells the user what is being installed and has them accept specific hooks. This binds whoever adds
explicit hook installation.

enforced_by: review

### R-W4C4Z: Stop hooks do not announce

The announcement is `--announce`.

enforced_by: review

### R-QGPGP: The hooks switch

The switch is `FARHELM_AGENT_HOOKS` in the supervisor's environment. Unset, empty or `all` enables every reporter (the
default); `none` enables none; a comma list of kinds enables only the listed kinds (the list names kinds to keep, not
kinds to disable). It is read once at supervisor start and carried as a seam value.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::parse_agent_hooks_covers_the_documented_grammar,
test:crates/farhelm/tests/e2e/hook_identity.rs::hooks_can_be_disabled_by_kind,
test:crates/farhelm-supervisor/src/service/core.rs::a_startup_opt_out_reaches_the_launch_decision

### R-8WV94: The pointer line

Beyond R-ANJE2 (one line for the agent, nothing on the terminal or on disk): the line is printed on stdout when the
injected command line carries `--announce`, after the report is written, and says that `$farhelm <request>` means the
`farhelm agent` CLI and that `farhelm agent instructions` explains it.

Why: the hook already runs, so the pointer costs nothing extra.

enforced_by: test:crates/farhelm/src/hook.rs::announce_writes_one_line_and_nothing_else,
test:crates/farhelm/tests/e2e/hook_identity.rs::an_announcing_hook_prints_exactly_the_pointer_line

### R-36P1Z: No Codex fallback

Codex injects a `SessionStart` hook's plain-text stdout as developer context, so the pointer uses that path for Codex
too.

Why: the overrides exist but replace the vendor's own base instructions rather than adding to them.

enforced_by: review

### R-FK6ZG: Muse's pointer

Muse feeds SessionStart stdout into developer context.

enforced_by: review

### R-X04V0: The pointer's shape

Stdout that starts with `{` and ends with `}` is parsed as JSON by Claude and Codex, and a failed parse fails the hook
run outright on Codex.

Why: every session pays for the line whether or not anyone ever says `$farhelm`, and JSON-shaped stdout is parsed by
both vendors.

enforced_by: test:crates/farhelm/src/hook.rs::the_pointer_line_is_plain_single_line_ascii

### R-E8CAF: Delivering extra instructions

- Claude, Codex and Muse: on the injected start hook as `--extra-instructions` (carried on the command because Muse
  scrubs its hooks' environment).
- Goose: in `FARHELM_GOOSE_EXTRA_INSTRUCTIONS` for its reporter.
- Pi and OMP: in the one `--append-system-prompt` value they already get (OMP keeps only the last such flag).

The hook prints them on the line after the pointer, so stdout still starts with the pointer.

enforced_by: test:crates/farhelm/src/hook.rs::an_announcing_hook_prints_extra_instructions_after_the_pointer,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::extra_instructions_ride_the_start_expansion_once_where_instructions_are_delivered,
test:crates/farhelm/tests/e2e/hook_identity.rs::extra_instructions_reach_the_injected_claude_start_hook_and_print_after_the_pointer

### R-0HP9G: Full instructions on demand

The verb list is generated by walking the binary's own clap definition rather than written by hand.

Why: a verb that exists but goes undocumented is one no agent ever discovers, and nothing else would notice.

enforced_by: test:crates/farhelm/tests/agent_cli.rs::instructions_print_every_verb_without_a_session, review

### R-4YEEQ: The instructions switch

Beyond R-035YF (on by default; `FARHELM_AGENT_INSTRUCTIONS=off` removes the pointer): the variable controls `--announce`
and is not re-read from the live environment.

Why: Codex fires `SessionStart` at the user's first prompt, arbitrarily long after launch, so a live read would let a
session launched under one setting announce under another.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::parse_agent_instructions_covers_the_documented_grammar,
test:crates/farhelm-supervisor/src/service/core.rs::a_startup_instructions_switch_reaches_the_launch_decision

### R-T4TAR: Two separate switches

Beyond R-V10HW (a launch with no hook has no pointer either).

Why: they fail in different directions: no hooks costs identity capture, no pointer costs an agent knowing the CLI
exists.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::instruction_delivery_follows_the_start_expansion,
review
