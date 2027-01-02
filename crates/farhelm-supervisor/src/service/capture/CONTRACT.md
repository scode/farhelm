+++
summary = "Conversation capture framework: only accepted reports introduce identities, report files and their drain, the five-step admission and default process attribution, ownership provenance and the offer gate, the per-launch identity hook and instructions pointer, the silent-hook warning."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/store"]
implements = ["sessions-restart","session-list","agent-integration","session-status-row","durability-and-upgrades","notifications-notices","harness-claude","harness-grok","session-creation","harness-codex","harness-omp","harness-muse","harness-antigravity","harness-custom","direct-agents"]
implements_rules = ["R-1DHJ0"]

[[owns]]
path = "crates/farhelm-supervisor/src/hook_report.rs"
tag = "move"
reason = "report file format shared with the CLI's hook; to service/capture/ with a crate-root re-export (or to the harness crate, follow-up 6)"

[[owns]]
path = "crates/farhelm-supervisor/src/service/capture.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/report_files.rs"
tag = "move"
reason = "applying hook-dropped report files; to service/capture/"

[[owns]]
path = "crates/farhelm-supervisor/src/service/report_watch.rs"
tag = "move"
reason = "report folder watcher; to service/capture/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "report files, the hook command lines every running session holds, the offer gate and the silent-hook warning are about 24 consumer rules; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "the report-file, hook command line and offer-gate rule summaries exceed the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 62 rules for reconciliation, attribution, admission, provenance columns, the report drain and the instructions pointer; splitting needs a module redesign (submodules)"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "the reconciliation, attribution, admission and report-drain rule summaries exceed the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Conversation capture

What the agent hooks, the rest of the supervisor and newer Farhelm binaries may rely on about conversation capture: how
a hook's report reaches the supervisor, which hook command lines a running session holds, when a captured conversation
may be resumed, and when a launch that never reports is flagged. A session's conversation identity comes only from an
accepted report (R-H4XZZ); this module is where reports are accepted. The user-facing account of hook injection is
`website/src/content/docs/docs/how-it-works/agent-hook-injection.md`.

## Summary

**Report files**

- R-FEZ5T: Report files sit in the supervisor's private state directory, and the supervisor checks the reporting
  process's ancestry before using what one says about a conversation (R-3ZMF0 has the one thing it uses before that).
- R-NMAB1: Each session has fixed report slots, each published atomically (latest.json, or selection.json plus
  enrichment.json for Codex and Grok, and Grok's prompt.json). Drain selection first, then order Grok's prompt and
  `Stop` by their event times when those establish an order. Otherwise apply the prompt first. Enrich only the matching
  selection. At most three reports, no queue; a lost Grok prompt or `Stop` is remembered (detail).
- R-0ZHE4: Two hooks firing at once race for a report slot, and the later rename wins (accepted).
- R-H7ARM: An unmarked nested runtime or an Antigravity subagent can take a report slot; the pin, the transcript check
  or ancestor correction deal with it (accepted gap in detail).
- R-D1NGW: Report pickup can lag, reports wait on disk while no supervisor runs, and a supervisor older than the hook
  may briefly miss reports mid-update (accepted).
- R-RJK57: A report made before in-memory publication waits on disk and is taken up by the first pass after publication,
  under the ordinary admission rules.
- R-EKKH5: `--vendor` is the report envelope's discriminator, taken from the installed entry point, never inferred from
  the payload.
- R-1Q22S: Reports carry a required closed-enum discriminator the doorway gates on; senders predating a required variant
  fail closed at decode and at the CLI flag.
- R-GFN9V: Hooks that predate the required `--vendor` discriminator fail closed.
- R-MJPB2: Pre-discriminator senders and outdated OMP reporter assets fail closed; neither is grandfathered.

**Report admission**

- R-BT97N: Report admission runs five ordered steps: cheap gating, the capture claim plus reload, chain proofs, one
  atomic compare-and-swap commit, then the mirror (list in detail).
- R-3ZMF0: A report rejected at any step before the write changes nothing durable, in memory, pending or offered, except
  that the news of a lost report it carries can make Farhelm more cautious about Grok's prompts (detail).
- R-E88T9: The report capture claim has no time limit; a slow wait is only logged.

**Hook command lines across versions**

- R-P6AC4: The hook command lines and flags a session holds (`farhelm internal hook --vendor <adapter>`, `--announce`,
  `--extra-instructions`, Muse's `--session-id` and `--supervisor-socket`) are a cross-version surface (list in detail).
- R-ESFX7: The outer hook timeouts in those declarations are part of the surface and bound how long a newer hook, and
  anything in front of it, may take (accepted gap in detail).
- R-WH6NC: Hook attribution matches the reporter's `<farhelm> internal hook …` argv and its `sh -c` trampoline
  syntactically, never by path, so an upgraded supervisor accepts an older hook.
- R-HP63B: Hook command lines run whatever binary is installed when they fire; the report file format is versioned, and
  a supervisor refuses a version it does not read.

**Per-launch hooks**

- R-32V9K: Per-launch hooks write nothing to Claude's configuration home and only a temporary profile to terminal
  Codex's (R-T7RS3). Only that file can outlive the process. Codex (Farhelm) uses neither a hook nor a profile.
- R-G0FD4: Sessions launched before Stop was injected keep their old argv until relaunch: a Codex pending clear cannot
  be confirmed, Claude's correction waits for another SessionStart, and Claude's Restart keeps checking the transcript
  file (R-KFY26) (accepted).
- R-CB872: For Grok's and Antigravity's hook files, the session hint and Restart wording use the per-generation setup
  result (so they explain an earlier launch after the opt-in changes), and a verified capture from an existing callback
  makes a launch with a resume command eligible for Restart at once, subject to the old Grok compatibility check
  (R-F9K19).
- R-6K6BY: The helm resolves the blocked-agent instruction from its ntfy settings at each create and Restart and sends
  it as `extra_instructions`. It stays out of the stored launch and fingerprint. Terminal Codex's profile carries it for
  one launch (R-T7RS3). Codex (Farhelm) can retain it in the thread's history (R-ZWYMS).

**The offer gate**

- R-YNEAA: Exact Resume of a kind that needs an ownership proof requires ownership version 1 on every surface; unknown
  versions keep their data but refuse Resume and promotion (Codex exception: R-ZFRHN).
- R-ZFRHN: Valid `codex:` v1 tokens admitted before the provenance column existed stay resumable at version 0; nothing
  ever upgrades a version after the fact.
- R-X4A5H: Terminal Codex, Grok and OMP require ownership version 1 for exact Resume through one per-kind predicate
  every surface consults (Codex exception: R-ZFRHN); Claude, Muse, Antigravity (TUI) and custom agents need positional
  pin checks at version 0; Goose and Pi keep their existing behavior (accepted gap in detail). Direct agents report over
  their protocol. Codex (Farhelm) needs a confirmed root (R-W5NN8).
- R-JCX4P: Claude takes no versioned ownership proof: no transcript verification, ownership version 0 and a false
  per-kind offer predicate, so existing captures stay resumable.

**The silent-hook warning**

- R-JWRWJ: An injected hook or verified persistent setup (R-1A9YK) arms the diagnostic. The supervisor logs once, 65 s
  after the first qualifying Enter following handoff (after the first recognized work following it, for an agent that
  reports only with its first prompt and whose reader has a working screen), if the launch has neither a captured
  identity nor ended. A session notification also requires a resume command, a report due by the first prompt and no
  reporter mismatch notice for that launch (detail).
- R-SQ4MM: A bracketed paste never counts as an Enter for that clock, and the terminal's automatic replies to the agent
  never carry one.
- R-RT1AZ: The silent-hook warning changes no Restart offer and no report admission rule.

## Rules

### R-FEZ5T: Where report files live

A report can also say that another one was lost. That needs no ancestry check, since all it can do is make Farhelm more
cautious about Grok's prompts (R-3ZMF0).

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_shelled_out_child_cannot_replace_the_foreground_report,
review

### R-NMAB1: Report slots

latest.json serves the single-report integrations, including Claude, Muse and Antigravity: their admitted SessionStart
and Stop each select a conversation under the pin, so a verified report needs no separate confirmation slot. Codex and
Grok use selection.json (`SessionStart`) and enrichment.json (their `Stop`), drained selection first. Enrichment is
refused without its selection, except that Grok's pinned process may report on another of its conversations to update
which ones are at rest (R-J5WYD). The separate slot keeps a long outage's enrichments from evicting the selection.
Grok's `UserPromptSubmit` uses prompt.json, because it can select (R-J5WYD) and its turn's `Stop` would otherwise evict
it. The directory is therefore bounded at three waiting reports with no queue, cap or eviction rule.

Grok's prompt and `Stop` carry the event's time when Grok supplies one, and a prompt without one cannot select. After
the selection, a pass applies a waiting prompt and `Stop` in the order of those times, and the prompt first if either
has none. A pass takes the prompt's slot before the `Stop`'s: Grok waits for the `Stop` hook before it sends a queued
prompt, so a `Stop` from just before the prompt is then known when the prompt is judged. The time is an optional field:
an older supervisor ignores it, and doesn't read prompt.json. A prompt from an older hook has no time and only enriches.

A prompt or `Stop` goes into its slot unmarked only by creating the file. A hook that finds the slot occupied replaces
the report with a marked one. Hooks go by the slot alone and read nothing into the private names of another hook or of
the supervisor. If the supervisor can't put back a report it took, because the slot was filled meanwhile, it keeps a
single private file per slot that says so until a pass has acted on it. If a pass finds either sign, it first treats
every conversation of the launch's Grok as busy (R-ZDDVD), whoever sent the report. Why: the lost report may have
started a turn, and a prompt judged without it could select a conversation the user left (R-J5WYD).

enforced_by:
test:crates/farhelm-supervisor/src/hook_report.rs::selecting_integrations_keep_enrichment_in_a_separate_slot,
test:crates/farhelm-supervisor/src/hook_report.rs::a_report_replaces_its_slot_atomically,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_pass_applies_selection_before_enrichment_for_both_integrations,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_pass_applies_grok_prompts_and_stops_in_the_order_they_happened,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_pass_reports_a_lost_prompt_or_stop_first,
test:crates/farhelm-supervisor/src/hook_report.rs::a_report_says_when_it_replaced_a_waiting_one,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_pass_takes_what_was_written_before_a_report_after_it,
test:crates/farhelm-supervisor/src/service/report_files.rs::a_report_that_cannot_go_back_marks_the_next_pass,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_follows_a_return_made_while_no_supervisor_runs

### R-0ZHE4: The slot race

enforced_by: review

### R-H7ARM: Nested runtimes and the slot

A nested runtime that carries no sub-agent marker (a second Grok started inside a Grok session, or any `agy` run inside
a Farhelm session, whose user-installed hooks are global) can take the slot within one pass or across an outage. The
existing pin can refuse it when applied. With no pin, the first admitted report can select its own conversation. An
Antigravity subagent sharing the main process can take the slot the same way before its transcript check (R-NEACN)
refuses it. A later verified report from a recorded ancestor can correct a child-first selection.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection, review

### R-D1NGW: Pickup lag and mid-update misses

macOS backend batching can add latency; pickup on Linux is normally well below a second. While a report that has to wait
is being tried again (R-ARERC), pickup of other reports can take up to the ticker's two seconds. A report made while no
supervisor runs waits on disk for the next one. A supervisor older than the hook binary (mid-update) may miss reports
briefly.

enforced_by:
test:crates/farhelm-supervisor/src/service/report_watch.rs::the_pause_grows_while_reports_are_put_back_and_then_starts_over,
test:crates/farhelm/tests/e2e/hook_identity.rs::a_report_made_while_no_supervisor_runs_is_applied_when_one_starts,
review

### R-RJK57: Reports before publication wait

The first pass after publication is the first one that finds the session's published entry for the report's launch. An
entry published without a terminal counts too: the report is then anchored through the socket its launch recorded
(R-T2GB1). Which reports still wait after that is R-ARERC's. This holds for every integration's reports, not only
Codex's.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::the_capture_pass_mirrors_a_claude_locator_stored_before_publication,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_report_before_publication_and_missing_file_refresh_the_offer,
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume

### R-EKKH5: The vendor flag

The Goose helper supplies its own value internally, so the persisted declaration keeps invoking the same command. The Pi
and OMP assets pass theirs on the spawned command line and keep their JSON `vendor` field purely as a consistency check.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_report_whose_vendor_disagrees_with_the_session_kind_is_rejected

### R-1Q22S: The closed discriminator

The report discriminator, agent kind and launch harness are separate closed vocabularies; adding a kind's discriminator
does not require a new launch-harness variant when its harness already exists.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse,
test:crates/farhelm-supervisor/src/hook_report.rs::the_report_file_shape_is_pinned

### R-GFN9V: Hooks without `--vendor`

The gate is R-1Q22S's discriminator.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse

### R-MJPB2: No grandfathering

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::a_hook_without_a_vendor_flag_fails_closed_at_parse,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_with_an_unverifiable_asset_file_fails_closed

### R-BT97N: The five admission steps

1. Cheap envelope, kind and generation gating with no vendor I/O: the report file's discriminator check re-applied
   against the fenced resolution, plus raw event, source and agent-identity validation before diagnostic sanitation.
2. The capture claim (one shared session-keyed `capture_locks` registry for report admission and readiness refresh,
   never the lifecycle claim; R-E88T9) and a reload comparing kind, generation and the complete prior binding.
3. The mutation-free runtime and vendor-root proofs over the recorded chain. Evidence recorded when the report was made
   cannot change during verification, so there is no repeat walk.
4. The atomic generation-plus-complete-binding compare-and-swap committing identity, locator, provenance, source and the
   readiness reset, and for pinned kinds the replacement pin and any correction notification, together, with the exact
   prior pin as an additional fence. A report from Grok's pinned process that can neither select nor enrich a Restart
   target keeps the pinned-process and generation checks, but its conversation's files aren't verified. It writes only
   what it changes in that process's record of conversations at rest (R-J5WYD), fenced by the generation under the
   claim. There is then nothing to mirror.
5. The mirror of only the committed result into the matching current-generation entry under the same claim.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::admitting_a_proven_binding_commits_version_atomically_with_cas, review

### R-3ZMF0: Rejection changes nothing

One narrow exception: a report can carry the news that another one was lost (R-NMAB1). Farhelm acts on that before it
judges the report, and keeps the result even if it then refuses it. All it does is treat every conversation of the
current launch's Grok as busy, so that fewer prompts can move Restart (R-J5WYD). The selection, its readiness, the pin
and the offer stay as they are. Why: the refused report may have taken the place of one from the pinned process, and the
loss is real whoever caused it.

A report from Grok's pinned process about a conversation that isn't selected is not a rejected one, although it selects
nothing. It is admitted for what it says about that conversation (R-BT97N).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_preserves_all_state_on_evidence_validation_and_write_failures,
test:crates/farhelm-supervisor/src/service/core.rs::a_codex_report_without_an_owned_host_changes_nothing

### R-E88T9: No time limit on the claim

Why: every operation under the claim is local and no hook waits on it.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::claude_report_survives_the_former_claim_deadline,
test:crates/farhelm-supervisor/src/service/core.rs::omp_report_survives_the_former_claim_deadline

### R-P6AC4: Hook command lines are a cross-version surface

The surface is `farhelm internal hook --vendor <adapter>`, with or without `--announce` (and, beside it,
`--extra-instructions <text>`), and for Muse also `--session-id` and `--supervisor-socket` (which name the session and
its supervisor even when Muse scrubs the hook's environment), as injected into Claude's `--settings`, Codex's per-launch
profile (`hooks.…`; `-c hooks.…` overrides in a legacy session) and Muse's `-c hooks=…` (R-YD5T9), and as the user
installs it for Grok and Antigravity. The durable rule is every hook command line a session holds; the list grows with
the harnesses. It is part of what running sessions hold across versions (`SHARED/running-sessions.md`).

enforced_by: review

### R-ESFX7: Outer hook timeouts

Accepted gap: sessions launched before an earlier upgrade still hold Claude's or Codex's old five-second limit, which a
hook that only writes a file fits easily; only a vendor holding stdin open could push one past it.

enforced_by: review

### R-WH6NC: Recognizing hook shapes

This holds for Claude, Codex, Muse, Grok, OMP and Antigravity.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::a_reporter_without_hook_shape_is_refused,
test:crates/farhelm-supervisor/src/procs.rs::a_shell_trampoline_invoking_only_the_hook_is_admitted, review

### R-HP63B: Hooks run the installed binary

An already-running session's hooks start writing report files from the new binary after an update, with nothing
re-issued. A refused format version is the brief update gap of R-D1NGW.

enforced_by: test:crates/farhelm-supervisor/src/hook_report.rs::the_report_file_shape_is_pinned, review

### R-32V9K: Per-launch hooks leave nothing behind

Beyond R-TMZS8 (a hook passed on the command line for one launch writes nothing the vendor owns): nothing is written to
~/.claude, and the flags cannot outlive the process they were passed to. Terminal Codex's configuration home (for a
structured launch, the one Codex reports when the launch asks it, with no fallback so an unanswered probe fails; asking
runs Codex, which keeps its own state files there as the session does; for a command launch declared as Codex, the login
shell's `$CODEX_HOME` or `$HOME/.codex` when unset or empty, without probing; R-T7RS3) gets only the launch's own
per-session profile file, which carries its hooks, and any workspace trust the launch selected, because Codex's
command-line overrides for them are deprecated: it outlives the process until a failed launch's unwind, a Restart or a
Delete unlinks it, best-effort, and a crash can leave it behind (R-T7RS3).

The hooks leave no trust state outside the file. Codex (Farhelm) has no such file. What the app server itself can save
about folder trust is covered by R-ZED3J.

enforced_by: review

### R-G0FD4: Launches from before Stop injection

Beyond R-37YHE (running Claude launches keep their old command line without Stop until relaunch): no polling or upgrade
machinery compensates for these gaps.

enforced_by: review

### R-CB872: The per-generation setup result

This concerns Grok's and Antigravity's persistent hook files. Beyond R-AHMF8 (their hook files are opt-in), a verified
capture from an existing callback immediately makes such a launch eligible for Restart if it has a resume command and
meets the old Grok check where applicable. A Grok ID alone is still pending until the required records verify (R-BJG3D).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/restart.rs::restart_hover_explains_grok_hook_setup_from_the_launch, review

### R-6K6BY: Extra instructions on create and Restart

The blocked-agent instruction travels as `extra_instructions` on `CreateSession` and `RestartSession` (protocol 94). A
retried create uses the retry's value. Each terminal Codex Restart writes a fresh profile with the value it was sent.
Changing the setting cannot erase instructions Codex (Farhelm) already put in a thread (R-ZWYMS). See R-E8CAF for
delivery.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_retry_takes_its_own_extra_instructions_and_is_not_refused_for_them

### R-YNEAA: Resume needs a proven binding

The surfaces are reload, the list and replay views, direct restart requests and pre-spawn verification, each with the
stored row's version beside the identity.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::an_unknown_provenance_version_is_preserved_with_no_resume,
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload

### R-ZFRHN: The Codex exception

The exception is deliberate and runs through the existing exact-record verifier. Bare IDs stay excluded, nothing is
backfilled, and file existence or a valid header can never upgrade a version.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::codex_resume_requires_provenance_except_its_documented_v1_tokens,
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_legacy_bare_codex_thread_never_offers_resume,
test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill

### R-X4A5H: Proofs per kind

Terminal Codex and Grok admission require foreground and record proofs, and their exact resume additionally requires
versioned proof that the binding was admitted under those proofs (version 1), subject to R-ZFRHN; OMP requires version 1
too. Claude, Muse, Antigravity (TUI) and custom-agent admission require the positional attribution and pin checks
(R-24QZG), and these captures use version 0; Antigravity (TUI) also verifies the reported transcript at admission
(R-NEACN). Goose and Pi keep their existing admission, resume and offer behavior. Direct agents need neither hook nor
pin. Their protocol reports the conversation ID to the supervisor's own runtime (R-H4XZZ). For Codex (Farhelm) only the
root thread qualifies, and opening it alone does not establish that Codex saved it (R-W5NN8).

Accepted gap: for Goose and Pi the discriminator alone adds no foreground protection.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_historical_codex_row_without_provenance_offers_no_resume_after_reload,
test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_parent_report_admits_version_1_with_resume,
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::muse_pin_corrects_ancestors_once_and_keeps_version_zero_resume,
review

### R-JCX4P: Claude stays at version 0

Claude's transcript proves nothing about ownership, so its existing captures stay resumable across the ownership change.

Why: changing the predicate would withdraw existing Restart offers, and the pin needs no versioned offer gate.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::claude_pin_corrects_ancestors_once_and_keeps_version_zero_resume

### R-JWRWJ: When the silent-hook clock starts

Beyond R-C7QWK (a minute after the first Enter the user sent once the agent started, or after the work that follows it):
the exact delay is 65 seconds. For an agent that reports only with its first prompt and whose reader has a working
screen, it counts from the first sample after that Enter whose reading recognizes work; a reading from change counting
never starts it, since a menu's redraw looks the same. For the others it counts from the Enter itself. The Enter is the
first input frame queued for the agent's terminal after handoff that holds an Enter (`capture::submits_a_line`): a
carriage return not preceded by ESC (Farhelm's own Shift+Enter sends `ESC CR` to insert a newline), in a frame the grid
input path queued for the agent's terminal host. Exceptions: R-SQ4MM, and an Enter that answers a recognized dialog
(R-F0RZ4).

If the launch still has no identity and has not ended, in an error or otherwise, the capture pass logs the diagnostic
once, even with Resume off (R-KR6HV). Only a launch with a resume command (R-QCJFR) whose agent should have reported by
the first prompt gets a session notification. An earlier reporter mismatch notice for that launch suppresses it
(R-4WRGJ).

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::hooked_launches_warn_once_after_input,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_notifies_once_unless_the_store_holds_an_identity,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_does_not_notify_for_an_agent_that_reports_after_its_reply,
test:crates/farhelm-supervisor/src/service/capture.rs::a_silent_hook_is_not_recorded_over_a_stored_identity_or_a_reporter_mismatch,
test:crates/farhelm-supervisor/src/service/capture.rs::only_a_real_enter_submits_a_line,
test:crates/farhelm-supervisor/src/service/capture.rs::a_submitted_command_is_no_missing_report_where_work_can_be_seen,
test:crates/farhelm-supervisor/src/service/capture.rs::an_ended_launch_gets_no_silent_hook_warning,
test:crates/farhelm-supervisor/src/service/ticker.rs::only_recognized_work_after_a_submitted_line_starts_the_report_wait,
test:crates/farhelm-supervisor/src/service/ticker.rs::a_sampled_codex_at_work_starts_the_report_wait_once_a_line_was_submitted

### R-SQ4MM: Pastes and terminal replies

Beyond R-C7QWK: a bracketed paste is judged whole and never counts; its newlines reach the agent as carriage returns
(the supervisor's grid input encoder converts them), inside the paste markers. The terminal's automatic replies to the
agent TUI's own queries (device attributes, cursor position, colour answers, focus reports) never carry a carriage
return, so an agent the user opened but has not typed into cannot trip the warning.

enforced_by: test:crates/farhelm-supervisor/src/service/capture.rs::only_a_real_enter_submits_a_line,
test:crates/farhelm-supervisor/src/service/grid_stream/tests.rs::a_bracketed_paste_is_wrapped_once, review

### R-RT1AZ: The warning is diagnostic only

enforced_by: review
