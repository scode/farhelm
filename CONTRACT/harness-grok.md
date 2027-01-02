+++
kind = "harness"
scope = "Grok Build 2.x and old Grok sessions: launch choices and permissions, opt-in hooks, backend ownership, report attribution and pinning, UUID selection, conversation records and Restart"
+++

# Grok

Grok's launch command and the Grok-specific rules of conversation tracking. Hook setup for Grok (an opt-in shared with
Antigravity) is in the agent-integration part; the cross-harness Restart promises are in the sessions-restart part.

## Summary

**Agent types and saved choices**

- R-WCS3E: Grok means Grok Build 2.x for new launches. Farhelm offers it as a distinct agent type
  (`--agent grok-build`). The old Grok type (`grok`) stays reserved. New launches cannot select or declare it. Launcher
  search for Grok offers the new type by name. The existing hook setup preference still controls the same Grok hook
  file.
- R-SN1KA: Old Grok sessions and saved choices remain readable without conversion. Recent setups for old Grok are
  hidden. Templates selecting or declaring it keep their bindings but must be edited to change or remove it before
  saving or applying. An earlier request may recover its original result but cannot start old Grok.
- R-FYFY9: Sessions that selected or declared old Grok cannot use Restart with, plain Replace, `agent replace` without
  launch flags or a template, `agent clone` or `spawn --inherit-agent`. Clone and Replace with require an explicit
  change or removal of the old choice. Where Replace would be offered, offer Replace with instead. A retired
  containerized session still supports only Delete.
- R-RQBTB: Plain Restart of an old Grok session requires verification that unified Grok can use the unchanged stored
  resume command to reopen that exact conversation with the same permissions. Otherwise explain why Restart is
  unavailable before stopping the session. Keep the saved command and capture. Never substitute a new conversation or
  silently change Guarded to YOLO.

**Launch**

- R-1HHAJ: Grok runs the official unified Grok Build 2.x `grok` CLI. Guarded explicitly enables a check that can refuse
  an action or ask for approval even if the user's default is unrestricted. YOLO explicitly disables approval checks.
- R-DGSFQ: Farhelm offers no Grok model picker and no effort picker, and refuses model and effort choices for Grok.
- R-SJG9F: Every generated Grok command, fresh and resume, keeps the backend inside the session's tracked process tree.
  A declared command gets the option through `{farhelm_args}` unless it seems to pick a backend or has the placeholder
  after Grok's `--`.
- R-VCH5M: A generated Grok resume keeps the permission flags before the unified CLI's exact conversation selector.
  Resume requires a verified capture and passes only its UUID as one literal selector value.
- R-R817Q: Grok Build 2.x reads Waiting from recognized trust questions, approvals, questions and plan approvals, with
  or without hooks. Unfamiliar screens and old Grok use generic activity status.

**Hook files**

- R-HR0F4: Grok's hooks/farhelm.json and Antigravity's Farhelm plugin folder belong to Farhelm and may be replaced or
  removed whole; manual hooks elsewhere still work.

**Conversation tracking**

- R-ZWC3B: Grok uses positional attribution under the session's terminal. Old Grok requires the emitter's own
  `--no-leader`. Grok Build 2.x requires proof from both the emitter and its immediate Grok launcher (detail). Missing
  or ambiguous proof refuses the report, including on pin replacement.
- R-5JY58: Farhelm pins the first admitted Grok reporter and its ancestors; a recorded ancestor's next `SessionStart`
  replaces a child-first selection with one notification per launch (unproven for Grok Build 2.x; this and the known
  gaps in detail).
- R-J5WYD: A Grok `SessionStart` with source `new` or `load` and an RFC3339 timestamp selects a UUID. On Grok Build 2.x
  a prompt selects another UUID only under all the conditions in detail (pinned process, conversation at rest), so
  Restart follows `/resume` (gaps in detail). Other events only enrich the selection. Child-marked ones never select.
- R-AZTQ6: Grok ordering: a different UUID needs a strictly newer timestamp, so one from after the computer's clock is
  set back may be ignored (accepted, detail); the same UUID may advance but not lower it, and an equal repeat keeps an
  established path; an ancestor's correction follows R-P5SW6; the order survives a supervisor restart (detail).
- R-BJG3D: When a report updates the selection, and immediately before Resume, bounded no-follow reads must verify the
  exact absolute path the selection then holds and the selected UUID against the saved conversation. The existing
  locator requires the updates and summary pair. For Grok Build 2.x the transcript lacks an embedded UUID, so the two
  saved session records must both verify it (detail). A filename alone never suffices. When only the read fails at
  admission, an earlier proven verification of the same path and UUID stands, except on an ancestor correction
  (R-WAVPT).
- R-MJ1HM: At Restart, missing or mismatched Grok evidence withdraws the offer but keeps the selected UUID and
  timestamp. Farhelm never scans Grok history, picks another conversation or derives a transcript path. Only the
  companion records in R-BJG3D may be located relative to the exact reported path, solely to verify the reported UUID.
- R-X7AK4: If Grok Build 2.x visibly fails to resume a verified UUID and opens a new conversation itself, Farhelm
  follows accepted reports (never retrying with a fresh command or another target; old Grok excluded; detail).
- R-YA6QK: Grok Build doesn't report a `/new` when it happens. Until Farhelm admits a new selection, a verified previous
  conversation stays the Restart target, including after exit. An empty conversation reported on exit makes Restart
  unavailable (both accepted, detail).

## Rules

### R-WCS3E: Grok Build 2.x for new launches

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::bare_grok_can_choose_its_agent_before_the_catalog_arrives,
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
review

### R-SN1KA: Old Grok sessions, templates and saved choices

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/recents_tests.rs::a_retired_setup_keeps_its_folder_but_is_never_offered_again,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::a_retired_declaration_on_a_shortcut_never_wakes_the_host,
review

### R-FYFY9: Starting over from an old Grok session

enforced_by:
test:crates/farhelm/tests/e2e/agent_listing_real_stack.rs::grok_generations_survive_adoption_without_permitting_old_launches,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::switching_to_grok_build_requires_an_explicit_choice,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::a_retired_declaration_leaves_command_repairs_to_the_user,
test:crates/gui/farhelm-gui/src/session_list/bulk_start_tests.rs::marked_old_grok_needs_an_edit_even_when_confirmations_are_skipped,
review

### R-RQBTB: Plain Restart of old Grok

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::old_grok_keeps_its_capture_but_refuses_every_restart,
review

### R-1HHAJ: The Grok command

Grok is both a structured harness and a durable agent kind. The permission flags are separate argv elements and precede
the resume selector (R-VCH5M).

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv

### R-DGSFQ: No model or effort choice

Why: those command-line contracts have not been verified.

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_rejects_unverified_model_choices, review

### R-SJG9F: Keep the backend inside the session

A backend shared across sessions can issue callbacks from outside the session's tracked process tree.

The option is `--no-leader`. Farhelm composes it into its own Grok Build commands, whose stored form stays what earlier
releases stored: a retried create and an agent's copy of a Guarded session are both compared with it. A command that
declares Grok Build gets the option through `{farhelm_args}` each time the session starts or restarts, whatever the hook
and instruction settings.

A custom command must put `{farhelm_args}` where Grok reads options. With the placeholder after Grok's bare `--` the
command still runs, on start and Restart, but without Farhelm's option, which Grok would read as prompt text. A wrapper
that accepts the placeholder's arguments but discards them also runs Grok without it. Unless such a command brings a
private backend of its own, Farhelm can't verify a new conversation for Restart. Only one verified before can be
restarted.

Farhelm adds nothing when the command already gives Grok a literal `--no-leader` or its opposite, `--leader`. Grok
refuses to start with both, and a command that asks for the shared backend keeps it on the same terms. Farhelm reads
only the simple Bash command that holds `{farhelm_args}`, after each word before the placeholder that names `grok`, up
to a bare `--`. It can't always tell Grok from a wrapper's value (`wrap --label grok --leader grok …`), so a wrapper's
own `--leader` after such a word counts as Grok's and costs Restart. One before it, or elsewhere in the script, changes
nothing.

Farhelm takes a `grok` for the program when it is the first word, when a leading `env` runs it and has only options
Farhelm knows, or, unless a leading `env` has an option Farhelm doesn't know, when it comes right after a `--`. What
follows that Grok's own `--` is prompt text, even the word `grok`. In the first two cases the words before it don't
count either.

Farhelm can't see an option that a script, alias, variable or quoted command (`sh -c`, `env -S`) adds, or that follows a
program with another name. There Grok gets `--no-leader` twice, which it accepts, or refuses to start because of a
hidden `--leader`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-helm/src/launches.rs::grok_build_composes_what_earlier_releases_stored,
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::a_declared_grok_command_gets_a_private_backend_unless_it_picks_one,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::the_private_backend_option_stays_out_of_a_declared_grok_commands_prompt,
test:crates/farhelm-supervisor/src/procs.rs::grok_build_requires_both_option_sets_on_their_own_processes,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/declared_command.rs::drift_grok, review

### R-VCH5M: Resume keeps the flags, and waits for a verified conversation

enforced_by: test:crates/farhelm-helm/src/launches.rs::grok_compiles_native_launch_and_resume_template,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::grok_resume_argv_fills_only_the_verified_uuid

### R-R817Q: What Grok's status is read from

Farhelm reads Grok Build's screen and terminal title. An open question wins over the signs of work that Grok keeps
showing beside it, also after the user moves the keyboard to the transcript. Text that quotes a question, in the
conversation or in an unsent draft, is not a wait. A command or agent still running in the background after a turn
counts as Running, because Grok starts another turn when it ends and a Restart would stop it. Unfamiliar screens use
generic activity status.

Only a session launched or declared as Grok Build 2.x is read this way. Old Grok, and a stored Grok session that doesn't
say which version it runs, keep generic activity status.

Why: Farhelm's Grok hooks are opt-in, so waits reported through them would be missed in most sessions.

Known gap: the layouts come from Grok Build 2.0.31. Its minimal mode, a form an MCP server asks for and the panel for
canceling a turn were not captured. Such a screen can read Running or Idle while Grok waits.

Known gap: an agent read from its screen has one status, and the question wins. Farhelm then can't confirm a command or
agent still running in the background, as with any agent in its own terminal (R-ZHVGQ covers weak activity detection).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_screen_rules_apply_only_to_grok_build_launches,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_cards_wait_through_every_title,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_cards_above_or_inside_the_composer_are_not_waiting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_work_is_read_from_the_title_or_the_rows_above_the_composer,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_unrecognized_screens_keep_generic_history,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in

### R-HR0F4: Hook files Farhelm owns

Grok's file is hooks/farhelm.json under `$GROK_HOME` (normally ~/.grok). Opt-in hook setup may replace the whole Grok
file, and the Antigravity removal instructions may tell the user to delete the whole folder. Existing manual hooks
elsewhere still work.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_file_grok_bytes_use_the_supervisor_override,
review

### R-ZWC3B: The Grok corridor

Pin the process that ran the hook after skipping hook trampolines. For Grok Build 2.x require the emitter's own verified
private backend options and a `--listen` socket bound by the verified CLI layout to the process ID of the Grok
invocation that started it through its verified launcher. That invocation must itself carry `--no-leader`. Require each
option as a standalone argument before any `--` on its own process. `--no-leader` takes no value, so repeating it
changes nothing (R-SJG9F); any other spelling of it, or `--leader` beside it, refuses the report. A wrapper's option or
a more distant ancestor's option never counts. Never accept a shared backend.

enforced_by: test:crates/farhelm-supervisor/src/procs.rs::grok_requires_no_leader_before_the_option_boundary,
test:crates/farhelm-supervisor/src/procs.rs::grok_requires_the_emitters_own_backend_evidence,
test:crates/farhelm-supervisor/src/procs.rs::grok_build_binds_the_backend_socket_to_the_invoking_cli,
test:crates/farhelm-supervisor/src/procs.rs::grok_build_requires_both_option_sets_on_their_own_processes

### R-5JY58: Grok's pin and ancestor correction

Farhelm pins the first admitted Grok reporter and its recorded ancestors. Later reports from a nested process cannot
replace the pinned parent's selection. A recorded ancestor's next `SessionStart` replaces a child-first selection and
records a notification once per launch.

Known gaps: a nested process can report first if the parent has not yet reported, and a conversation stored before the
upgrade that introduced the pin can have no pin. The tests of the correction cover only the old Grok. For Grok Build 2.x
it is unproven: it needs the outer Grok's backend among the nested reporter's recorded ancestors, and nobody has
recorded a real process tree that shows whether it is there.

enforced_by: test:crates/farhelm/tests/e2e/hook_identity.rs::grok_parent_corrects_a_child_first_selection,
test:crates/farhelm-supervisor/src/procs.rs::grok_attributes_the_nested_reporter_and_keeps_its_ancestors, review

### R-J5WYD: What a Grok callback may select

On a Grok Build 2.x launch a `UserPromptSubmit` moves the selection to its conversation when all of these hold:

- The launch's pin already names the process that sent it, and Farhelm has admitted a `SessionStart` from that process
  on schema 49 or later. A process that took the pin with a `Stop` still needs one.
- It carries no child marker.
- It carries its transcript path and its own RFC3339 time, strictly newer than the current selection's (R-AZTQ6).
- Its conversation was at rest: the process's newest event there, by event time, was a `SessionStart` or `Stop` more
  than five seconds older than the prompt. A `Stop` that arrives after a later prompt doesn't count, whenever Farhelm
  reads it. Without such a record the conversation counts as busy (R-ZDDVD). When a prompt or `Stop` was lost unread
  (R-NMAB1), every conversation does, before any report is judged, until an event newer than that.

In the conversation already selected, a prompt needs no rest and only moves the time on, never back (R-AZTQ6). Any other
`UserPromptSubmit`, and every `Stop`, may supply an exact path, as saved-record evidence, only for the selected UUID.
They cannot replace it, and only a `SessionStart` corrects a child-first selection. From the pinned process, one for
another conversation is admitted only to update which ones are at rest. That needs no saved files. A prompt that then
selects has its own verified like any other selection (R-WAVPT).

Why: Grok Build 2.0.31 sends no `SessionStart` when `/resume` returns to a conversation its process has already loaded,
so the next prompt is the first callback that names it. But Grok also submits a prompt by itself that was queued when
the user left with `/new`. It looks the same, except that it comes right after that conversation's `Stop`. The five
seconds keep it from moving Restart away from the conversation the user is in.

Accepted: until the first prompt that selects, Restart still offers the conversation the user left. That is normally the
first one after `/resume`. It is a later one, after another finished turn there, if the user prompts within five seconds
of that conversation's last reply, if its last turn sent no `Stop` that Farhelm received (cancelled or failed), or if
several prompts or turns passed while no supervisor ran. In a Grok that was already running at the upgrade to schema 49,
it takes a `SessionStart` first, for example from the prompt after `/new`.

Known limits: a queued prompt that Grok sends more than five seconds after the `Stop` can move Restart. A conversation
evicted from the 16-entry record has the same delay as above.

enforced_by: test:crates/farhelm/src/hook.rs::grok_requires_ordering_only_for_session_start,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::enrichment_is_confined_to_the_selected_uuid,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::a_selecting_prompt_follows_the_selection_order,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::only_a_rested_conversation_lets_a_prompt_select,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_ignores_a_stop_that_arrives_after_a_later_prompt,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_follows_a_conversation_resumed_inside_grok,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_returns_after_resuming_from_the_welcome_screen,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_ignores_a_queued_prompt_in_a_left_conversation,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_restart_ignores_a_queued_prompt_sent_while_no_supervisor_runs,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_only_the_pinned_process_returns_by_prompt,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_build_a_pin_taken_by_a_stop_allows_no_return_by_prompt

### R-AZTQ6: Grok ordering

A selection stores the callback's canonical RFC3339 timestamp in the locator. An equal repeat of the same UUID, or a
prompt there with an older time, preserves an established path and may fill an absent one. Enrichment must match the
selected UUID. A prompt in the selected conversation moves the time on where R-J5WYD's process condition holds, so that
an older report from a conversation the user was in before stays refused. This locator transition is what makes the
order survive a supervisor restart. A recorded ancestor's correction is R-P5SW6.

Accepted: after the computer's clock is set back, a conversation that Grok starts or loads, or that the user returns to,
can carry an earlier time than the stored one. Farhelm then refuses it as older, without telling the user, and Restart
resumes the earlier conversation, until a selecting report carries a later time than the stored one. Why: ordering
reports by arrival instead would risk accepting late ones.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::different_sessions_require_a_strictly_newer_selection_time,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::repeated_session_start_is_monotonic_for_one_uuid,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::enrichment_is_confined_to_the_selected_uuid,
test:crates/farhelm/tests/e2e/hook_identity.rs::grok_selection_survives_enrichments_made_while_no_supervisor_runs

### R-BJG3D: Grok readiness

For the existing locator, the first record of the exact reported absolute updates.jsonl must use the
`_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a complete,
bounded UTF-8 JSON document carrying the same UUID at `info.id`.

For Grok Build 2.x require a readable, nonempty transcript in the verified format at the exact reported absolute path
ending in `agent-host/projects/<project>/agent-transcripts/<UUID>/<UUID>.jsonl`. Both UUIDs must match the selected
UUID. Only then may Farhelm check `sessions/<UUID>/meta.json` and `sessions/<UUID>/session.sqlite` under that same
`agent-host` directory, including committed changes in the database's write-ahead log. The complete bounded metadata and
database manifest must both name that UUID and agree on the saved root, which must exist in the database. Never modify
vendor files, accept a prefix of a metadata document or retry a failed verification under another layout (R-WAVPT).

A later report for the same path and UUID whose read fails keeps the earlier proven verification, since Restart verifies
again; an ancestor correction does not (R-WAVPT). Missing or invalid records make the selection not ready.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/report_retry.rs::a_failed_read_keeps_a_verified_grok_conversation_ready,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::exact_updates_and_sibling_summary_gate_resume,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::unified_records_must_agree_on_id_and_root,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::committed_wal_updates_count_without_vendor_writes,
test:crates/farhelm-supervisor/src/agent_kind/grok/evidence.rs::transcript_path_binds_both_ids_and_the_store

### R-MJ1HM: Restart's Grok evidence check

Missing or mismatched evidence withdraws the resume offer while preserving the selected UUID and timestamp.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::grok_prepublication_binding_reconciles_and_file_loss_withdraws_resume,
review

### R-X7AK4: Grok lookup failure

After Farhelm checks the saved target and invokes Grok Build 2.x with its exact UUID, Grok may visibly report failure
and open a new conversation itself. Farhelm follows the usual accepted reports even then: a new selection supersedes the
previous target and stays pending until verified. Farhelm never retries with a fresh command or another target. This
exception does not apply to old Grok.

enforced_by: review

### R-YA6QK: When Grok reports a `/new`

Grok Build 2.0.31 runs no hook on `/new` or `/clear`. It may send the new conversation's `SessionStart` with the next
prompt, when the user types `/resume` or another `/new` before one, or on exit. The left conversation's `SessionEnd`
arrives only at exit, with the same reason as an ordinary quit, so it can't tell Farhelm to withdraw the offer. Until
Farhelm admits a new selection, the verified conversation the user left remains the Restart target under the usual file
checks. That conversation is still saved.

If Grok exits first, the left conversation stays the Restart target only if Farhelm admits no replacement. Grok
sometimes reports an empty conversation with a `SessionStart` as it quits after `/new`. That one has no records to
verify, so Restart is then unavailable, although the user never sent a prompt in it.

An admitted `SessionStart` withdraws the previous offer at once, before the new path is known, and the new UUID stays
pending until its records verify. This gap does not weaken validation of callbacks that do arrive.

Why: no event Farhelm receives says that the conversation was left, and the `SessionStart` of an empty conversation on
exit looks like any other. If Grok starts to report the `/new` itself, this gap should go.

enforced_by: review
