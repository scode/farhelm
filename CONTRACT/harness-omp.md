+++
kind = "harness"
scope = "OMP: approval modes and thinking levels, no waiting detection, report-only integration with omp: locators, foreground proof and gated asset, nested-wrapper capture loss"
+++

# OMP

OMP's launch choices and the OMP-specific rules of conversation tracking. OMP's model choice is shared with Goose and Pi
(R-4DPD7, in the harness-goose part), and its capture loss under nested resident wrappers is an accepted gap of R-JJ44G
in the sessions-restart part. The cross-harness report rules R-A01NM, R-EV9NR, R-8XGJP and R-NWSAY are in the
sessions-restart part.

## Summary

**Launch choices and status**

- R-Z7D9B: OMP offers seven thinking levels without `auto` and the modes yolo, guarded (preselected,
  `--approval-mode write`) and approve; smart approve and chat are refused.
- R-0YQ0K: OMP has no waiting-state recognition: an OMP approval prompt shows generic running/idle status (a settled
  scope decision).

**The reporter extension**

- R-QXYF0: OMP agent launches and command launches declaring OMP get Farhelm's private extension at `{farhelm_args}`;
  Farhelm does not check that it fits, so a misfit is the user's to fix.
- R-NE68J: OMP admission accepts only the current binary's reporter asset, so any change to the asset's bytes or name
  must be surfaced as a retirement: older OMP sessions lose tracking until relaunched.
- R-EYYXD: OMP sessions launched under the old gateless asset fail closed (they run with no capture) until a relaunch
  installs the current asset.
- R-KX083: An OMP launch whose conversation reporter is unrecorded or differs from the running Farhelm's gets a
  session-tracking notification. Only these refused reports notify. When the installed file differs, name it and advise
  removal, then Restart if a saved conversation can resume, or Replace with… otherwise.

**Reports and locators**

- R-D3WQT: OMP reports must come from the foreground runtime under the agent terminal; nested runtimes, unclassified
  intermediaries, Node-run OMP, unknown wrappers, ambiguous package scripts and an unreadable Bun or Node root refuse
  (known gap in detail).
- R-KZNCQ: OMP admission requires launch provenance (the current gated asset recorded, its bytes re-verified) and
  process attribution to the launched runtime.
- R-DTBX4: The OMP session-file header is only a pre-resume file-to-ID check, not ownership evidence; a parent lineage
  field never rejects a report.
- R-HW0AW: OMP locators use an `omp:` prefix and Pi's `pi:`; they are never interchangeable, and neither passes as a
  plain conversation ID for other agent types.
- R-C75GB: OMP captures admitted under the ownership proof carry version 1 with no historical exception: older OMP rows
  offer no Resume until their first proven report.

**Resume**

- R-A4311: Before an OMP resume, the reported file's header (after at most one title slot) must be a version-3 session
  header with the reported ID. A failed check withdraws the offer and refuses the request. Only a missing file also
  notifies. An OS read error keeps Resume and refuses only that Restart with a retry message naming the file and the
  error (R-816JY). Neither case launches fresh.
- R-V8M7M: OMP's vendor isolation is enforced at the locator and report boundary, not by file bytes (a title-less OMP
  header looks like a Pi file).
- R-X27CD: OMP can move a conversation's file without a subscribed event, so an immediate exit can leave a stale locator
  (accepted); pre-resume verification keeps it from resuming an absent file. OMP was observed (18.2.4) to persist `/new`
  eagerly, so an empty fresh conversation can carry a resume offer at once.
- R-4A28N: An OMP conversation stored outside a session file or compressed to `.jsonl.gz` cannot be verified, so its
  resume offer withdraws (accepted; fail closed).

## Rules

### R-Z7D9B: OMP thinking and modes

OMP requests `off`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max` thinking through `--thinking <effort>`; OMP's
own `auto` level is not offered. The modes compile to `--approval-mode`: `yolo` to `yolo`, `guarded` (preselected;
workspace edits are approved automatically and other actions ask) to `write`, and `approve` to `always-ask`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::omp_vocabulary_is_closed_and_model_optional,
test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode

### R-0YQ0K: No waiting state for OMP

This is a settled scope decision, not a detection gap.

enforced_by: review

### R-QXYF0: OMP's private extension

OMP (the `omp` program, the `@oh-my-pi/pi-coding-agent` CLI) is a report-only integration beside Pi. A command launch
that declares OMP gets the extension where its `{farhelm_args}` stands. Farhelm does not inspect the command to decide
whether the extension fits.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_injection_requires_both_policy_and_verified_artifact, review

### R-NE68J: Changing the OMP asset retires running sessions

Any change to the OMP asset's bytes or name makes every OMP session started before it lose conversation tracking until
relaunched, so such a change is a retirement of what running sessions rely on and is surfaced as one
(`SHARED/running-sessions.md`).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed, review

### R-EYYXD: Sessions under the old gateless asset

They stay runnable, with Restart unavailable for lack of a capture.

enforced_by: test:crates/farhelm-supervisor/src/pi_extension.rs::omp_gated_asset_publishes_beside_the_old_artifact,
review

### R-KX083: An unverified or mismatched OMP reporter notifies

When there is no record of the launch's reporter, for example after restoring an older backup, the session-tracking
notification says that Farhelm cannot verify the reporter. When the installed reporter file differs from this build's,
the notification names the file and tells the user to remove it so Farhelm can reinstall it (R-EAW2W), then to use
Restart if Farhelm has a saved conversation to resume, or Replace with… otherwise. A missing or unreadable file alone
does not notify. Every other refused report is the system working and never notifies (R-EZETZ, in the
notifications-notices part).

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_recorded_older_reporter_warns_once_per_launch,
test:crates/farhelm-supervisor/src/service/notifications.rs::unverified_omp_reporter_advice_depends_on_the_saved_conversation,
test:crates/farhelm-supervisor/src/service/notifications.rs::changed_omp_reporter_names_the_file_and_an_available_recovery,
review

### R-D3WQT: What refuses OMP attribution

Beyond R-JJ44G (OMP refuses an unclassified intermediary when another resident wrapper sits below it): OMP reports must
come from the foreground OMP runtime under the session's agent terminal (the Bun-executed bundle or source-tree entry,
or the compiled target), reached through the launch's own launcher and trampoline shapes and nothing else. For every
launch program these refuse: nested or additional session-hosting runtimes of any kind (a nested OMP process that
inherited its credential included); unclassified intermediaries; Node-executed OMP; unknown wrappers; ambiguous package
scripts; and a Bun or Node root process above the reporting runtime whose arguments cannot be read, which would
otherwise let a nested runtime below it stand as the emitter.

Known gap: where `sh` is dash, an npm launch keeps its `sh -c` process resident and runs without capture or Restart
(R-DZ8TK).

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_nested_omp_runtime_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::a_node_executed_omp_entry_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::an_omp_launch_refuses_an_unreadable_runtime_root_above_the_emitter,
test:crates/farhelm-supervisor/src/procs.rs::an_interactive_shell_below_an_omp_runtime_is_refused, review

### R-KZNCQ: The OMP ownership proof's root leg

The root leg is a composition of two facts. Launch provenance: the session's durable launch record names the current
gated asset, installed for that launch, and the file's bytes are re-verified, so a reload is proven rather than trusted;
this establishes that the launch installed the gated reporter. Process attribution: the reporter descends from that
launched runtime. Together they imply the report passed the asset's context gate. The gated reporter emits only from the
interactive context, so a delegated task, workpool or revival child stays silent, while a separately launched
interactive child is refused by process attribution instead.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_for_a_launch_without_provenance_fails_closed,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed,
test:crates/farhelm-supervisor/src/service/core.rs::omp_child_report_before_parent_establishes_nothing

### R-DTBX4: The OMP header is not ownership evidence

Why: legitimate forks carry a parent lineage field.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::omp_header_verification_accepts_only_the_session_shapes_it_parses,
review

### R-HW0AW: `omp:` and `pi:` locators

An OMP report carries the same durable locator shape as Pi, under an `omp:` prefix instead of `pi:`. An OMP locator is
never accepted for a Pi session or the reverse.

enforced_by: test:crates/farhelm/src/hook.rs::vendor_payloads_encode_locators_per_vendor_and_stay_closed, review

### R-C75GB: OMP captures carry version 1

Like Codex's, with no historical exception.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_parent_report_admits_version_1_with_resume,
review

### R-A4311: OMP's pre-resume header check

Farhelm reads a bounded prefix of the reported file without following symlinks, skips at most one leading shape-checked
title slot (a fixed-width 256-byte record OMP rewrites in place), and requires the next record to be a `type:"session"`
header at `version: 3` carrying the reported ID. Any other content fails the check. What counts as a failed check, what
withdraws the offer and what notifies are as for Pi (R-ATR1C).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::omp_header_verification_accepts_only_the_session_shapes_it_parses,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::omp_record_reads_refuse_symlinks_and_non_regular_files,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_notify_only_when_withdrawing_a_missing_file,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_withdraw_invalid_targets_silently,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_keep_resume_on_read_errors, review

### R-V8M7M: Vendor isolation at the locator boundary

A session header with no title slot cannot be told apart from a Pi-shaped file by its bytes, so OMP and Pi are kept
apart by per-kind locators and report acceptance.

enforced_by: test:crates/farhelm/src/hook.rs::vendor_payloads_encode_locators_per_vendor_and_stay_closed, review

### R-X27CD: Files that move without an event

The stale locator lasts until the next subscribed event.

enforced_by: review

### R-4A28N: Conversations Farhelm cannot verify

The withdrawal is fail closed, not a silent fresh start.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_fileless_parent_withdraws_the_resume_offer,
review
