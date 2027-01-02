+++
summary = "The Supervisor state and its lifecycle verbs, plus the shared part of conversation report admission: create (bounds, seal, working-directory permission), plain Restart resumes (with exceptions), Restart with, named starts, prompt delivery, terminal_missing; the capture claim, reports made before publication, the dispatch by agent kind, and Goose and Pi admission. Admission for Claude, Codex, Grok, Muse, OMP, Antigravity and custom agents, and the process-pin judge, are in vendor."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/core/vendor","crates/farhelm-supervisor/src/checkouts","crates/farhelm-supervisor/src/checkouts/trash","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/farhelm","crates/farhelm-common","crates/farhelm-helm","crates/farhelm-proto/src/gui_api","crates/farhelm-supervisor/src/grid","crates/farhelm-terminal-emulator","crates/terminal-host","crates/agent-host"]
implements = ["session-creation","sessions-lifecycle","sessions-restart","environments-sandbox-sessions","agent-cli-core","destructive-consent","host-operation-waits","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-custom","harness-opencode","sessions-delete","checkouts-trash","harness-goose","terminal-tabs","process-cleanup","durability-and-upgrades","notifications-notices","agent-cli-launch","agent-integration","terminal-core","direct-agents","session-view","launcher-flow","hosts-connection","launch-agent-options","checkouts","session-status-row","open-url-and-tunnels","harness-pi","agent-cli-approvals","environments-containers","attachments","security","agent-cli-environments","session-list","session-identity","hosts-provisioning","environments-credentials"]
implements_rules = ["R-FNKWQ","R-5SAXR"]
exports = ["crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/service/core/host_launch"]
mixed = ["crates/farhelm-supervisor/src/service/core"]

[[owns]]
path = "crates/farhelm-supervisor/src/service/core.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/resume_goal.rs"
tag = "permanent"
reason = "shared admission for Restart and named Create in the mixed core directory"

[[owns]]
path = "crates/farhelm/tests/e2e/restart_with_resume.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 36 consumer rules across create admission, the seal, restart offers, Restart with, named starts and prompt delivery; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "36 rule summaries come to 5.8 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"


[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "the lifecycle and shared report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Supervisor lifecycle verbs

What the rest of the supervisor, the helm and agents in sessions may rely on from the supervisor's lifecycle verbs: what
create, Restart, Restart with and a tab open admit or refuse, what a restart offer means, named starts, and the dormant
running-agent prompt, and how a starting supervisor tells a holder of its state directory on its way out from one
serving. The product promises behind them are in the session-creation, sessions-restart and harness parts; how report
admission decides is in this module's `INTERNALS.md`, per harness in `vendor/INTERNALS.md`, and for the steps every
report goes through in the `CONTRACT.md` of `crates/farhelm-supervisor/src/service/capture`.

## Summary

**Admitting create, Restart and tab open**

- R-RASGT: Create, Restart and tab open check search permission on the working directory as the host's user before
  starting; the refusal names the folder and a refused create adds no session.
- R-7DQPY: If permissions change after that check, the host can still fail to enter the directory and reports its own
  launch error (known gap).
- R-3J0VK: Every create that would launch, Restart, Restart with, in-place Replace and tab open check the seal and
  refuse with `ErrorKind::Sealed`, which means nothing was created (list in detail; a replay that only answers is
  R-KY294).
- R-KY294: A replay that only answers an existing session still answers on a sealed supervisor.
- R-HS1AQ: `SessionList.sealed` carries the seal on every listing, because the hello is sent only once per connection.
- R-AR07K: The 64 KiB create bound counts the launch as its stored JSON (escapes and field names count), slightly
  stricter than the typed text; Restart with applies the same bound.
- R-D2NYC: A leading `~/` executable (after the wrapper prefix) must be expandable before create or retry allocates a
  checkout or Restart stops the agent; spawn applies the same expansion.
- R-8637G: Only a full-authority create or restart request can opt in to writing the Grok and Antigravity hook files.
- R-1F0W7: A pending first attempt is relaunched only from its stored row and only if its launch, its folder (after `~`
  expansion) and, when the retry gives one, its title agree with the retry's; otherwise the retry is refused with
  `Conflict`, or with `Internal` when the refusal can't be recorded (detail).

**Plain Restart resumes (with exceptions)**

- R-JB9SF: Plain Restart resumes the session's own conversation (exceptions in detail); the agent relay has no selector
  for a different conversation.
- R-F9K19: `RestartOffer` is `resume` when captured conversation fills the resume command (plus old-Grok R-SMPC8) or,
  for a direct agent, its protocol confirmed a captured conversation and its run can continue (R-A6JEC). An unconfirmed
  Codex (Farhelm) root means `not_captured` (R-W5NN8), with no fallback to a previous ID. Other refusals are
  `not_captured`, `no_conversation_reporting`, or `no_resume_command` (detail). `SessionInfo` carries the current
  launch's known tracking skip as an optional explanation exactly when missing capture blocks resume and the skip
  explains the refusal. An omitted reason, including from older peers and cached rows, gives no explanation and replaces
  any prior reason on refresh. Never expose an earlier launch's reason for a later or possibly later launch (R-6EKEX).
  The reason changes neither `RestartOffer` nor conversation admission.
- R-28TJF: The `resume` offer keeps its spelling, because agents in running sessions read it.
- R-8J5JV: Restart refuses with a `Conflict` naming the reason before anything is stopped if the offer is not `resume`
  or a failed conversation report read is still being retried within R-ARERC's bounded window. Naming a conversation in
  Restart with bypasses both checks (R-RG0ME). A directly integrated agent's offer withdrawn for its current run binds
  only Restarts of that launch, named or not (R-A6JEC).
- R-AB6EZ: A resume command must contain `{conversation}`; a legacy session that stored one without it keeps it, but it
  is never run.
- R-CMP9H: Ordinary restarts that resume keep the captured identity, its source, its ownership version and any persisted
  direct-agent model/effort overrides (Restart with clears the overrides); launch-provenance columns clear, among them
  the shared report pin (`codex_report_pin`), Grok's conversations at rest (R-ZDDVD) and OMP's reporter asset and launch
  program (a fresh Claude start clears the capture too, R-XV9Y4).
- R-W4EKP: Plain Restart and capture use the saved custom-agent launch, even after the helm edits or deletes its
  registration.
- R-JVJKA: The terminal Claude saved-transcript check assumes the supervisor sees Claude's filesystem; behind a
  home-remapping wrapper, Restart without a recorded finished turn starts fresh, with a notification (known gap; see
  R-KFY26).
- R-NMG3V: `SessionInfo::terminal_missing` is set when the supervisor holds no agent terminal or its host is known gone;
  an unreadable terminal, or an exited agent whose terminal holds output, keeps it clear.

**Restart with**

- R-QN0AS: `RestartSession` optionally carries `with`, the replacement launch; the exact-version handshake refuses an
  older peer that would ignore it.
- R-VE4WN: Restart with validates the replacement launch as create does, then, before destructive work, checks it
  against the stored launch and the current `Resume` offer (what named Restart with bypasses is R-RG0ME; for a directly
  integrated agent's other launch, its stored capture's offer, R-A6JEC). An in-place Replace uses create's checks
  without requiring the same kind or type, a resume command or the offer.
- R-PHAQ3: Restart with publishes the new session entry, listing and reply (restart offer included) from the replacement
  launch and its snapshot.
- R-C0AHZ: Only a definitive relaunch failure (nothing outside the database left running) restores the previous launch;
  every other outcome keeps the replacement. An in-place Replace then never reads the previous agent's host.
- R-8G7M0: The final relaunch comparison still fences a conversation report that races Restart, except one that only
  changed how the same Claude conversation is stored before the old agent was gone, or when the same Grok one was last
  selected (detail). An in-place Replace compares the launch number instead.
- R-E8RX5: Restart with and an in-place Replace are the only exceptions to the create-time immutability of a session's
  launch.

**Codex (Farhelm) resume**

- R-KA324: Resume only a current durable capture in the same folder on this host. Recheck the root, competing owners,
  goal and launches before stopping or resuming. Approval can cover an unknown goal but never an unverified thread. For
  a user, inspect with the capture's launch. For an agent request, use the exact launch the helm authorized, wrapper
  included (R-PQBQ7). On agent Restart require a stored launch match before inspection. A named in-place Replace takes a
  named Create's inspection and excludes its own session from competing owners.

**Named starts**

- R-FKKYZ: Before admission a named start's agent-only eligibility, raw selector and bounded executable argv are
  validated, with no unfilled conversation slot and no placeholder program. A terminal agent requires one whole Farhelm
  argument slot. A directly integrated agent requires its unchanged start command with no such slot.
- R-RG0ME: Named Restart with requires a stored resume command (a directly integrated agent's protocol stands in for
  one) and bypasses only the captured-target offer, the active failed-read report retry refusal (R-8J5JV), the legacy
  Codex refusal, locator filling and report-only target verification.
- R-K2W85: A named create uses the Resume hook phase and runs the transient argv while saving the ordinary launch.
- R-QK7WW: A new managed checkout refuses a named start before its recovery encodings are involved.
- R-TM4A8: Both the launch and the transient serialized inputs count toward the existing request bounds.
- R-K6R66: The agent create request's named selector is protocol-gated, so an older peer cannot silently start the wrong
  conversation.

**Running-agent prompt delivery (dormant)**

- R-BWH48: (Dormant) `PromptSession` is a supervisor-owned mutation, so losing the requesting connection does not cancel
  a paste midway.
- R-5AZYG: (Dormant) Prompt delivery holds the target's lifecycle claim through the last send and needs a live agent
  terminal reading Running or Idle; a directly integrated agent's goes through its runtime instead (R-D4659).
- R-ZD519: (Dormant) Delivery to a terminal agent is one bracketed paste then the submit bytes, as two confirmed sends
  without taking over a viewer, and is refused unless the emulator has caught up with its host and records bracketed
  paste on.
- R-E4NJS: (Dormant) Agent-requested prompts have no receipt store or idempotency key, and those typed into a terminal
  no queue. A lost or failed reply may follow partial or complete input, so a retry is a new send.
- R-76E2N: The supervisor checks status for agent-requested prompts and never gates attached-client typing on status.
  The desktop app separately checks status before typing a voice prompt (R-D30DP) or an uploaded file's path (R-FSQB0).

**Claiming the state directory**

- R-SKQ6W: A new supervisor's state-directory claim treats a connection dropped before the hello as a holder on its way
  out, not one serving.

## Rules

### R-RASGT: Working-directory admission

Before starting a terminal, Create, Restart and tab open check that the host's effective user has search permission for
the working directory. On failure they refuse, and the refusal names the folder. A create refused by this check adds no
session.

enforced_by: test:crates/farhelm/tests/e2e/launch_sentinel_error_status.rs::create_refuses_a_directory_it_cannot_enter,
test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_refuses_a_directory_it_cannot_enter, review

### R-7DQPY: The permission check is point-in-time

The admission check of R-RASGT is a point-in-time check. If permissions change after it, the host can still fail to
enter the working directory, and then reports its own launch error.

enforced_by: review

### R-3J0VK: Where the seal is checked

Beyond R-GF2WF (a sealed sandbox refuses every new session and run): the seal is checked with `ErrorKind::Sealed`, which
on its own says nothing was created. A sealed refusal records nothing, so `create_unaccepted`, which needs a durable
refusal record, stays false. It is checked:

- at the top of `create_session_admitted`, after reservation resolution, which every create passes through: the helm's
  own create, Replace's replacement, agent spawns and creates, a keyed retry that would launch, and managed-checkout
  recovery, whose inspect-only path offers no recovery on a sealed supervisor;
- at Restart, Restart with and an in-place Replace, after their lifecycle claim;
- at a tab open, after its lifecycle claim.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_last_sessions_delete_seals_and_refuses_every_new_session_or_run,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_create_retry_after_the_seal_is_refused,
test:crates/farhelm-supervisor/src/service/handlers.rs::recovering_an_accepted_checkout_launch_after_the_seal_is_refused,
review

### R-KY294: Replays still answer when sealed

A keyed replay that only answers an existing session still answers on a sealed supervisor; only work that would launch
is refused.

enforced_by: review

### R-HS1AQ: Every listing carries the seal

Beyond R-3XMAB (a sealed sandbox reports the seal in every session listing): the field is `SessionList.sealed`.

Why: the hello is sent once per connection.

enforced_by: test:crates/farhelm-supervisor/src/service/handlers.rs::the_seal_outlives_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/handlers.rs::a_sealed_supervisor_reports_the_seal_even_when_its_listing_fails

### R-AR07K: How the create bound counts

Beyond R-34SJ0 (create text must fit in 64 KiB): the bound counts the launch as the JSON it is stored and fingerprinted
as, so quotes and backslashes in a command count twice and the field names count too. This is slightly stricter than
counting the text the user typed (accepted). Restart with applies the same bound to its replacement launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::an_oversized_resume_command_is_refused_before_anything_is_stored,
review

### R-D2NYC: A home-relative executable is checked before anything is allocated or stopped

The supervisor checks that a leading `~/` at the executable slot after the wrapper prefix can expand before create or
retry allocates a checkout or Restart stops the running agent. Spawn applies that same expansion.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::create_refuses_unexpandable_wrapped_custom_program,
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_resolves_home_relative_command_with_and_without_a_wrapper,
review

### R-8637G: Who may opt in to hook files

Only a full-authority create or restart request can opt in to writing the Grok and Antigravity hook files.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out,
review

### R-1F0W7: A keyed retry relaunches only what it agrees with

Beyond R-WS66A (keyed creates are judged by what they resolve to now): every attempt resolves afresh and the helm keeps
no record of a key. A create the first attempt left pending is still relaunched from its stored row (`validate_retry`),
never from the retry's resolution, and only when launches, folders and titles agree; a stored one that differs is
refused as a `Conflict`. The folder is compared after `~` expansion; a title the retry leaves out is not compared.

When the refusal can't be recorded, for example because the earlier session shows signs of a launch and is kept
(R-DS43B), the reply is `Internal`. It quotes the conflict and says that the key is not spent.

Why: under a request fingerprint the helm approved and YOLO-checked the retry's launch, folder and title, so a differing
stored launch would run unseen.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_refused_repeat_keeps_a_session_that_has_run,
test:crates/farhelm-supervisor/src/service/core.rs::an_agent_retry_whose_launch_changed_is_not_relaunched_from_the_recorded_one,
test:crates/farhelm-supervisor/src/service/core.rs::a_retry_whose_directory_was_repointed_is_refused_rather_than_relaunched

### R-JB9SF: Plain Restart resumes the session's own conversation

Beyond R-75ND8 (Restart resumes the session's own conversation): the agent relay has no selector for a different
conversation. The exceptions are named Restart with (R-RG0ME) and a Claude Restart without a recorded finished turn
whose reported transcript does not exist, which runs the start command instead (R-0ZB62, R-KFY26) unless that start
command fails the pre-stop checks (R-3NW63). Grok Build 2.x can itself open a new conversation after a visible lookup
failure (R-75ND8). R-Q6EV7's older launches with a bare `--` in Custom flags don't resume either.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_restart_runs_the_filled_resume_command, review

### R-F9K19: What a restart offer says

For Codex (Farhelm), the offer says nothing about whether Codex can still read the thread or what work it might start on
resume. Those checks belong to the attempt (R-KA324).

`RestartOffer` is `resume` when the supervisor can fill the session's resume command with a captured conversation it
accepts. For old Grok, keep the capture on a compatibility refusal and explain the reason separately (R-1DHJ0, R-C34JG).
Recheck compatibility before stopping anything.

A directly integrated agent has no resume command (R-CWSC0). For Codex (Farhelm), a new thread ID alone never qualifies.
Opening a fresh root withdraws any earlier capture before publication (R-W5NN8). Until confirmation, neither that root
nor an older ID in a racing snapshot can supply an unnamed Restart target. Codex gives no flush guarantee even on
accepting a turn. If resume fails, surface the failure. Never start fresh or retry the old ID.

A direct agent's offer is `resume` once the conversation its protocol reported has been captured, and `not_captured`
until then, and also while its current run is known to continue no conversation (its agent advertised neither resume nor
load), though the capture is kept (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC). Otherwise it names why it
cannot:

- `not_captured`: an agent type that reports conversations but has no usable identity (nothing reported yet, an identity
  from before ownership proofs, a Pi or OMP file that no longer matches, or an old Grok identity whose compatible
  resumption is unproven), or a directly integrated agent whose current run can continue no conversation, whose kept
  capture only a Restart with another launch uses;
- `no_conversation_reporting`: a session with no integration at all;
- `no_resume_command`: a launch with no stored resume command: a command launch that declared an agent type without
  opting into Resume, or an older agent launch from before resume commands were stored.

`SessionInfo` carries the current launch's known tracking skip as an optional explanation exactly when missing capture
blocks resume and the skip explains the refusal. An omitted reason, including from older peers and cached rows, gives no
explanation and replaces any prior reason on refresh. Never expose an earlier launch's reason for a later or possibly
later launch (R-6EKEX). The reason changes neither `RestartOffer` nor conversation admission.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::the_restart_offer_reflects_exactly_what_could_honestly_be_run,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::restart_explains_the_launch_policy_after_the_host_policy_changes,
test:crates/farhelm-supervisor/src/service/capture.rs::a_capture_can_remove_a_tracking_blocker_without_changing_the_offer,
test:crates/farhelm-supervisor/src/service/core.rs::old_grok_keeps_its_capture_but_refuses_every_restart,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_direct_agent_offers_resume_once_its_protocol_reports_a_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture

### R-28TJF: The `resume` spelling is fixed

The reason values replaced `fresh_only` and `fallback_template` (history).

Why: agents in running sessions read the value.

enforced_by: review

### R-8J5JV: A restart without a `resume` offer is refused first

A directly integrated agent's `not_captured` for a current run that can continue no conversation is the runtime's, not
its capture's: it refuses a plain Restart and a Restart with the same launch, named or not, and a Restart with another
launch is judged by the stored capture's offer instead (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC).

An unnamed Restart checks for an active failed-read retry after the decision-time report drain and after the refusals
that the stored launch, the replacement launch (R-VE4WN) and the offer already settle and that waiting cannot cure
(among them a launch Farhelm no longer restarts, `no_resume_command` and `no_conversation_reporting`). It comes before
`not_captured` and the refusal of an unverified resume target, and before the checks of the program, the working
directory (R-2S528), stop consent, Grok's version (R-XQKAZ) and the user manager (R-CEY1Z), which also run before
anything stops. So a session whose unread Grok replacement withdrew its offer (R-WAVPT) is told that the read is still
being retried. A report put back because the store or terminal host could not be read has no such window and does not
refuse Restart.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_unnamed_restart_waits_for_a_failed_report_read,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_read_retry_does_not_hide_a_permanent_restart_refusal,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_named_restart_bypasses_a_failed_report_read,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::restart_resumes_once_the_read_retry_ends,
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::an_untimed_report_wait_does_not_refuse_restart,
test:crates/farhelm-supervisor/src/service/core.rs::only_a_resume_offer_relaunches,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_refuses_a_non_resume_offer_without_changing_settings,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_restart_whose_agent_cannot_continue_fails_and_withdraws_restart

### R-AB6EZ: Resume commands carry `{conversation}`

No new session can carry a placeholder-free resume command. A directly integrated agent's launch has no resume command
at all: it resumes through its protocol (R-CWSC0).

enforced_by: review

### R-CMP9H: What an ordinary restart keeps

Restart with clears a direct agent's overrides in the transaction that opens the new generation, even if the submitted
launch equals the stored one. Only a definitive abort restores them with the previous launch (R-C0AHZ, R-BQ832).

Why: the report pin, Grok's conversations at rest and the OMP provenance columns describe the launch process, not the
conversation.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_resume_relaunch_keeps_the_identity_the_agent_reported,
test:crates/farhelm-supervisor/src/store.rs::relaunch_clears_omp_provenance_when_the_publish_lands_nothing

### R-W4EKP: Plain Restart uses the saved custom launch

Beyond R-H4WEE (existing launches keep their commands and capabilities when a registration changes): plain Restart and
capture run from the launch the supervisor saved, not from the helm's current registration, even after the helm edits or
deletes that registration.

enforced_by: review

### R-JVJKA: The saved-transcript check and Claude's filesystem

Beyond R-KFY26 (without a recorded finished turn, a missing Claude transcript starts fresh): the check (R-0ZB62) assumes
the supervisor sees Claude's filesystem. Behind a wrapper that gives Claude a different view of its home while keeping
its process ancestry visible, a Restart without a recorded finished turn starts fresh and says so. With one the check is
skipped (R-D91AD), so a transcript Claude's own retention cleanup removed gives Claude's error.

enforced_by: review

### R-NMG3V: `terminal_missing`

A Restart reply describes the terminal published for the new run. A directly integrated agent's flag follows its agent
host instead (`crates/farhelm-supervisor/src/direct_agent`, R-KS6WW).

enforced_by:
test:crates/farhelm-supervisor/src/service/status.rs::listing_marks_a_gone_terminal_missing_even_if_its_handle_is_retained,
test:crates/farhelm/tests/e2e/host_terminals.rs::terminal_availability_follows_the_published_host_across_restart

### R-QN0AS: `RestartSession` carries the replacement launch

Why: a peer that ignored `with` would relaunch with the old settings and still report success.

enforced_by: review

### R-VE4WN: Validating the replacement launch

For Restart with, the supervisor validates the launch exactly as create does before it looks the session up. Then,
before destructive work, it checks it against the stored launch (same launch kind and agent type, a resume command, no
legacy session) and the current `Resume` offer, and fills the new resume command with the captured conversation. Named
Restart with bypasses the captured-target offer and locator filling (R-RG0ME). A directly integrated agent's replacement
needs no resume command, since it resumes through its protocol (R-CWSC0), and a switch between a directly integrated
agent and a terminal agent is refused: the launch kind and agent type stay. Its other launch is checked against the
stored capture's offer, not the one withdrawn while its current run can continue no conversation, which binds only the
same launch (R-8J5JV).

An in-place Replace validates its launch the same way but needn't match the stored launch's kind or agent type or have a
resume command or the `Resume` offer.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_checks_settings_and_identity_before_stopping,
test:crates/farhelm-supervisor/src/service/core.rs::restart_with_keeps_kind_and_type_and_needs_a_resume_command,
test:crates/farhelm-supervisor/src/service/core.rs::restart_with_refuses_create_check_failures_before_lookup,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_refuses_a_harness_mismatch,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_refuses_a_launch_kind_change_without_changing_settings

### R-PHAQ3: Restart with publishes the replacement

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::restart_with_claude_yolo_updates_live_and_future_restarts, review

### R-C0AHZ: Which launch survives a failed Restart with

A definitive relaunch failure restores the previous launch with the rest of the previous run, except the outcome and
address when Restart kept the host of a launch later than the row's (R-6EKEX). Every other outcome keeps the
replacement, because its process has started or may have: a relaunch that published its new process and then hit a
cleanup or reply error, an ambiguous failure left for reload to reconcile, and a crash after the generation opened. A
definitive failure whose undo the database refuses also keeps the replacement as launching; a directly integrated
agent's session then still reads its previous host after Restart
(`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832). The same rules apply to an in-place Replace except
that a session keeping the replacement never reads the previous agent's host. The entry a failed relaunch republishes
describes whichever launch the row then holds. A later restart uses the stored launch.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::replacement_keeps_the_new_agent_when_recovery_cannot_restore_the_old_one,
test:crates/farhelm-supervisor/src/service/core/tests/replace_failures.rs::replacement_survives_a_supervisor_crash,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_with_keeps_the_published_terminal_when_the_reply_fails,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_restart_with_whose_undo_fails_keeps_the_edit_for_retry,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
test:crates/farhelm/tests/e2e/host_relaunches.rs::undo_after_restore_keeps_the_surviving_later_terminal,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_chat_restart_after_undo_recovers_the_later_transcript_on_reload,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_unsaved_undo_leaves_the_replacement_launchs_model_alone,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_refused_restart_with_keeps_the_previous_launch,
test:crates/farhelm/tests/e2e/host_relaunches.rs::an_interrupted_restart_with_keeps_its_launch_through_the_next_start,
test:crates/farhelm/tests/e2e/host_relaunches.rs::a_restart_with_whose_confirmation_fails_keeps_its_launch

### R-8G7M0: The relaunch comparison fences racing reports

After the stop, Restart reads the capture again. If it names the same Claude conversation in another form (R-MY1TD),
Restart goes on with that form, also for the transcript check (R-31KTP). If only the time of a Grok selection differs,
which a newer prompt in that conversation can move (R-AZTQ6), the comparison lets Restart go on and keeps the stored
time. The ID, path, readiness and ownership version must still match. Any other change stops the relaunch, after the old
agent has been stopped. An in-place Replace doesn't compare the capture. It requires the launch number the user saw.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_turn_finished_while_the_old_agent_stops_is_resumed,
test:crates/farhelm-supervisor/src/store.rs::a_prompt_in_the_same_grok_conversation_keeps_the_restart,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_survives_a_prompt_while_it_stops_grok,
test:crates/farhelm-supervisor/src/store.rs::a_refused_replacement_commits_nothing, review

### R-E8RX5: A session's launch is otherwise immutable

enforced_by: test:crates/farhelm-supervisor/src/store.rs::replacement_and_undo_account_for_every_session_column, review

### R-KA324: Inspecting and resuming a Codex (Farhelm) thread

`InspectResumeGoal` takes either a session to restart (optionally with an edited launch or a named target) or a named
Create's folder and launch. Validate the launch and selector, expand the folder, apply Create's folder checks and
establish its canonical identity. Pin every Codex (Farhelm) launch to its canonical directory. Keep the original
spelling for the session. Before spawning anything require a current capture of that exact ID on this supervisor, in
that canonical folder, in a stored agent-host row with a structured Codex (Farhelm) launch. An unnamed Restart needs its
own capture. A named start can use another row's. A template, an older launch record or a terminal Codex locator cannot
supply it.

For a user inspection, run the capture's already accepted launch, wrapper included. For an agent request the helm
authorizes the command first (R-PQBQ7). Require that exact launch for the check, including its wrapper, even when
another launch captured the named thread. On an agent Restart refuse a stored launch mismatch before starting the check.
The capture proves the thread and folder, not permission to run a different command. The actual mutation checks again
using the launch it would run. Both apply the normal endpoint restrictions and folder substitutions. Each check starts a
private app server under the login shell in the verified directory, stripping `FARHELM_SESSION_TOKEN`,
`FARHELM_SUPERVISOR_SOCK` and `FARHELM_CODEX_ENDPOINT_TOKEN` before the shell and again before exec. Allow four seconds
for the exchange and 1 MiB total stdout including startup output and notifications. Discard stderr and end the probe
process group even on failure.

Initialize with `explicitGatewayOauth` on and `experimentalApi` off. Require an absolute Codex home and a usable gateway
provider. `thread/read` with `includeTurns: false` must return the exact non-ephemeral root, that provider, the exact
canonical directory and no turns. Only then ask `thread/goal/get`. Never open the conversation with `thread/resume` to
find out whether resuming it is safe.

A null goal or a valid matching paused, blocked, usage-limited, budget-limited or complete goal means inactive. Identify
an active goal by SHA-256 of the serialized goal excluding only `tokensUsed`, `timeUsedSeconds` and `updatedAt`.
Validate these fields too. Progress while the user decides or while the previous run stops cannot invalidate consent. An
edit to the objective or budget does. Missing, malformed, mismatched or unrecognized goal data and lookup failures mean
unknown. Inspection returns the classification (including the digest for active), thread ID, proposed launch and, for
Restart, expected stored launch. It returns no objective and reserves nothing while the user decides.

Every actual resume requires that exact answer, even for inactive. An inspection failure reported as unknown cannot
waive the mutation's independent proof of the thread. Refuse a missing or changed answer. Bulk Restart accepts only
inactive. Bulk Replace cannot use a named start or discard a captured Codex (Farhelm) thread even when Resume is
unavailable. Consent to stop an agent is separate (R-BB0YW).

For a mutation that would launch, claim the thread without waiting and hold the claim through publication. A settled
keyed Create replay opens nothing. Even a refusal because another session still owns the thread consumes the key. Retry
with a new key once the conflict clears (R-J2SY6). Check the durable capture and competing owners before and after each
mutation probe. Exclude the session being restarted. An in-place Replace naming a conversation takes the same inspection
as a named Create and likewise excludes its own session from the competing owners. Refuse if another session might still
be running and has that direct capture, a direct runtime that might own or be opening the thread, or a terminal Codex
capture whose verified persistent thread ID matches (R-893NT), even if the terminal session cannot resume. A stored
error alone doesn't establish exit. This claim coordinates direct resumes on one supervisor. A terminal or outside
writer can still open or change the thread after the check. On failure never start fresh or fall back to a pre-clear
capture.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/replace_checks.rs::replace_rechecks_the_inspected_goal_after_stopping,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_resume_decision_covers_one_thread_and_both_launches,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::named_resume_requires_a_current_direct_capture_in_the_same_folder,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::terminal_thread_ownership_survives_a_failed_record_refresh,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unknown_goal_consent_still_requires_a_verified_captured_thread,
test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::inspection_uses_a_private_connection_and_never_resumes,
test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::metadata_must_prove_the_exact_root,
test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::a_goal_timeout_never_means_no_goal,
test:crates/farhelm-supervisor/src/direct_agent/codex/probe.rs::goal_consent_binds_the_objective, review

### R-FKKYZ: Validating a named start

The start-shape check is shared with ordinary starts. A directly integrated agent's launch has no Farhelm argument slot
and takes its conversation over its protocol, so its named start must be the launch's own start command, unchanged
(R-K2W85). For Codex (Farhelm), a well-formed selector still has to pass R-KA324.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_start_refuses_unsupported_destinations_and_commands,
test:crates/farhelm-supervisor/src/service/core.rs::a_named_restart_needs_a_resume_command_or_a_protocol_that_resumes,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_restart_with_refuses_malformed_argv_without_stopping_the_old_run

### R-RG0ME: What a named Restart with bypasses

The conversation is named, so a newer report still being read cannot change which one is resumed. Launch kind and
harness, directory identity, stop consent and lifecycle claims still apply. A directly integrated agent's launch has no
resume command (R-CWSC0). Its named Restart with needs none. ACP needs no capture. Codex (Farhelm) requires a current
capture of the named target and a matching goal decision (R-KA324). Both take the same fresh-host path as a plain
Restart, carried transcript included, with the named conversation in place of the captured one for the new run's
protocol to resume or load (`crates/farhelm-supervisor/src/direct_agent`, R-A6JEC). Its named start is the launch's own
start command (R-FKKYZ), as for a named create (R-K2W85). While its current run is known to continue no conversation, a
named Restart with the same launch is refused as a plain Restart is, since it too runs as a Restart that would fail
(R-8J5JV).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_named_restart_bypasses_a_failed_report_read,
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_restart_with_uses_the_requested_target_and_only_reports_capture_it,
test:crates/farhelm-supervisor/src/service/core.rs::a_named_restart_needs_a_resume_command_or_a_protocol_that_resumes,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_named_restart_with_resumes_the_named_conversation,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_restart_whose_agent_cannot_continue_fails_and_withdraws_restart,
review

### R-K2W85: A named create saves the ordinary launch

The transient argv is never saved as the session's launch. A directly integrated agent's named create runs its ordinary
start and hands the named conversation to its protocol, which resumes or loads it (R-A6JEC). For Codex (Farhelm) pin the
launch to the canonical folder that qualified the capture and require R-KA324 before launching.

enforced_by:
test:crates/farhelm/tests/e2e/restart_with_resume.rs::named_create_runs_once_and_reports_identity_without_changing_saved_launch,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_named_create_resumes_the_named_conversation

### R-QK7WW: Managed checkouts refuse named starts

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::named_start_refuses_unsupported_destinations_and_commands

### R-TM4A8: Named starts and the request bounds

The bound is the 64 KiB create bound (R-AR07K).

enforced_by: review

### R-K6R66: The named selector is protocol-gated

An older peer would ignore the selector.

enforced_by: review

### R-BWH48: A prompt survives its requester's connection

Delivery runs from the paste's opening marker to its submit.

enforced_by: review

### R-5AZYG: When a prompt may be delivered

`PromptSession` takes the target's lifecycle claim through the final confirmed send and reads its stored activity
synchronously. A directly integrated agent has no terminal to type into: its runtime takes the prompt as the agent's
next turn under the same claim, refused while the agent waits on the user, has ended or cannot be read
(`crates/farhelm-supervisor/src/direct_agent`, R-D4659).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::prompt_delivery_preserves_paste_bytes_and_submits_idle_and_working_agents,
review

### R-ZD519: How a prompt is typed

Delivery writes to the session's agent terminal through its runtime: one bracketed paste, then the per-kind submit
bytes, as two confirmed sends. Its internal bounded chunking keeps one opening and one closing paste marker around the
whole message. The terminal's emulator must have caught up with its host and record the program's bracketed paste mode
as on; otherwise delivery is refused. A directly integrated agent is not typed into: its runtime sends the prompt as a
turn (R-D4659).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::prompt_delivery_preserves_paste_bytes_and_submits_idle_and_working_agents,
test:crates/farhelm-supervisor/src/service/core.rs::prompt_delivery_refuses_live_programs_with_paste_mode_off,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_to_a_host_agent_is_gated_on_its_paste_mode,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_prompt_waits_for_a_recovered_host_terminal_to_catch_up

### R-E4NJS: No prompt queue or idempotency

A directly integrated agent's runtime does queue a prompt behind a running turn when its agent takes no prompt mid-turn
or R-S4ME6 holds it, and while its session starts or a conversation clear runs (R-D4659, R-BWGME), but that queue is the
agent's next turns. The runtime records what became of a prompt for viewers (R-ACCKR). Each delivery here gets a new ID,
so a retry is still a new prompt.

enforced_by: review

### R-76E2N: Typing is never gated

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::an_upload_shows_its_path_instead_of_typing_it_to_a_waiting_agent,
review

### R-SKQ6W: A holder that drops connections is on its way out

The claim also treats a connection dropped before the hello as a holder on its way out, not as one serving, for whatever
starts a supervisor without the desktop app's wait for a stopped predecessor to finish exiting.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_waiting_claim_waits_for_a_holder_whose_socket_drops_connections_unanswered,
test:crates/farhelm-supervisor/src/service/core.rs::a_hello_dropped_by_the_peer_is_told_apart_from_a_refusal
