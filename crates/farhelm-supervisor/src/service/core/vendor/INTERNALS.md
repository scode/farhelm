# Vendor report admission: internals

Rules for changing shared process-pin admission and per-harness report admission for Codex, Grok, Muse and OMP.

## Summary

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

**Codex**

- R-JZY2N: When pin liveness evidence is unavailable, the current binding is kept and the Codex report is tried again
  for a limited time (R-ARERC), then refused.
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
  before Resume, which substitutes the UUID, never a path; when only the read fails at admission, an earlier proven
  verification of the same UUID and file stands (exceptions in detail).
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

## Rules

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

### R-JZY2N: Unknown pin liveness keeps the binding

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_report_waits_while_the_pinned_process_cannot_be_read,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_unreadable_process_settles_the_report_after_the_window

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

Beyond R-BJG3D, admission verifies the required records under the shared claim. When that read fails, a selection an
earlier report verified for the same UUID and file, stored at ownership version 1, stays ready, since Restart verifies
again. Otherwise the selection is stored as not ready at once, so that an earlier conversation or a corrected child's is
never left on offer, and the report is tried again for a limited time (R-ARERC). An ancestor correction, and missing or
invalid records, never keep readiness. Farhelm never scans history or derives a transcript path. It locates only the
prescribed companion records relative to the reported path (R-MJ1HM). Restart's withdrawal, notification and read-error
verdicts for that evidence are R-GPBTV's.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::grok_resume_argv_fills_only_the_verified_uuid,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::unified_records_must_agree_on_id_and_root,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::committed_wal_updates_count_without_vendor_writes,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_failed_read_keeps_a_verified_grok_conversation_ready,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_grok_report_without_an_earlier_proof_is_not_ready,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_unreadable_replacement_withdraws_the_old_grok_offer_at_once

### R-PHNHV: Where Grok finds its reporter

Beyond R-KPPX6 (Grok and Antigravity hook setup is a helm-wide per-agent opt-in): the reporter is found in the agent's
configuration, not on the command line.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-XEC2N: Muse shares Claude's admission

Beyond R-9V221 (Muse uses Claude's pin, correction, dead-pin release and relaunch rules): the shared rules include the
capture claim, the authoritative kind and generation reload, the complete-binding-plus-pin CAS, preserved original
ancestors, dead-pin release only outside the full incoming chain, and, on unknown liveness, keeping the binding and
trying the report again for a limited time (R-ARERC) before refusing it.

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
test:crates/farhelm-supervisor/src/procs.rs::a_direct_bun_launch_refuses_an_unmatched_bun_root_above_a_nested_omp,
test:crates/farhelm-supervisor/src/procs.rs::every_omp_launch_refuses_an_unreadable_runtime_root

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
