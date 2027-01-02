+++
kind = "harness"
scope = "Grok Build 2.x and old Grok sessions: launch choices and permissions, trust switch, opt-in hooks, backend ownership, report attribution and pinning, UUID selection, conversation records and Restart"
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
- R-NGR7Y: A trust switch passes `--trust`. With it, or with the user's own `--trust` or `--trust-folder` in Custom
  flags, Grok keeps trusting the folder or its git repository (detail).
- R-7WKQ4: Trust that Grok saved for a new managed checkout at its initial launch is removed, best effort, at archive or
  missing-retirement; other trust stays.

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
- R-J5WYD: Only a Grok `SessionStart` with source `new` or `load` and an RFC3339 timestamp selects a UUID;
  `UserPromptSubmit` and `Stop` only enrich it, and child-marked callbacks never select.
- R-AZTQ6: Grok ordering: a different UUID needs a strictly newer timestamp, so a conversation started or loaded after
  the computer's clock is set back may be ignored (accepted, detail); the same UUID may advance but not lower it;
  enrichment inherits the selection's timestamp; the order survives a supervisor restart (ancestor correction in
  R-P5SW6). An equal repeat of the same UUID preserves an established path and may fill an absent one.
- R-BJG3D: At admission and immediately before Resume, bounded no-follow reads must verify the exact reported absolute
  path and the selected UUID against the saved conversation. The existing locator requires the updates and summary pair.
  For Grok Build 2.x the transcript lacks an embedded UUID, so the two saved session records must both verify it
  (detail). A filename alone never suffices. When only the read fails at admission, an earlier proven verification of
  the same path and UUID stands, except on an ancestor correction (R-WAVPT).
- R-MJ1HM: At Restart, missing or mismatched Grok evidence withdraws the offer but keeps the selected UUID and
  timestamp. Farhelm never scans Grok history, picks another conversation or derives a transcript path. Only the
  companion records in R-BJG3D may be located relative to the exact reported path, solely to verify the reported UUID.
- R-X7AK4: If Grok Build 2.x visibly fails to resume a verified UUID and opens a new conversation itself, Farhelm
  follows accepted reports (never retrying with a fresh command or another target; old Grok excluded; detail).
- R-YA6QK: Grok Build doesn't report a `/new` at once, nor a `/resume` back to a conversation it has loaded. Until
  Farhelm admits a new selection, Restart offers the previous conversation, even after exit. An empty conversation
  reported on exit makes Restart unavailable (all accepted, detail).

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

### R-NGR7Y: Grok's trust switch

The switch is off by default and follows the same destination policy as the other agents' (R-3WWNF, R-WCNA4, R-DAWVX),
under **Agents → Grok Build 2.x**. With trust off Farhelm passes nothing and Grok asks as usual. The flag sits with the
other options, before the resume selector and `{farhelm_args}`. Command launches get none.

A `--trust` of the user's own in Custom permission flags stays, and Farhelm still adds its own: the flag can only turn
trust on and Grok accepts it twice. Alone it lasts just as long, so the approval card and the folder pin treat it as
trust (R-HMFAM, R-FEC0R), also under its other name, `--trust-folder`.

Grok trusts the folder in its own `--cwd` when it has one, not the folder it starts in. So Custom permission flags can't
hold `--cwd` (R-QTED7). A session saved with it keeps it on Restart, and a `--trust` beside it then trusts that folder.
An approval card for such a Restart says so (R-HMFAM).

Given `--trust`, Grok saves the folder as trusted in its own trust file (trusted_folders.toml in Grok's home), or the
whole git repository when the folder is in one (R-AHMF8). So the choice outlives the session and holds outside Farhelm,
and the switch's help, the hint and the approval cards say so. Turning the switch off later doesn't take that back.
Grok's own `/hooks-untrust` does, and Farhelm does it for a managed checkout that goes (R-7WKQ4). The help and the cards
also say, as for the other agents, that the repository's hooks, settings and commands can run without asking (R-ZASES,
R-HMFAM).

Unlike Claude's edit (R-40REP), this doesn't skip the home folder and its parents, because Grok's trust of a plain
folder doesn't reach the folders below. Grok Build 2.0.31 still asked in a trusted folder's subfolder and in a
repository inside a trusted one, but not in that repository's own subfolders. In a home folder that is itself a git
repository, it trusted only the subfolder it was started in and still asked in the next one. Its documentation agrees,
and counts the home folder and the filesystem root as trusted. Not tried: a home folder inside a larger git repository,
where trust given beside the home folder might cover it.

With trust off, Grok asks only where trusting the folder would let something run, which includes any hook file in Grok's
home, Farhelm's among them.

A helm from before the switch would repeat a saved `--trust` when it clones a session into another folder, because it
doesn't know the flag is a trust choice. The protocol version excludes such a helm (R-BHMV9).

Why: the maintainer wanted the same choice as for Claude, whose trust also outlives the session, because either way the
user's own agent configuration changes.

enforced_by: test:crates/farhelm-helm/src/launches.rs::workspace_trust_compiles_only_for_supported_harnesses,
test:crates/farhelm-helm/src/launches.rs::custom_delimiter_keeps_every_farhelm_argument_in_options,
test:crates/farhelm-helm/src/workspace_trust.rs::grok_trust_sits_beside_the_users_own_trust_flag,
test:crates/farhelm-proto/src/io.rs::handshake_refuses_protocol_mismatch,
test:crates/gui/farhelm-gui/src/settings/tests.rs::every_trust_switch_says_which_launches_it_covers,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::groks_band_says_grok_remembers_the_answer,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/workspace_trust.rs::drift_grok, review

### R-7WKQ4: Removing the trust Grok saved

The same rule as for Claude's trust (R-TG45F, R-GBBY9): only the launch that creates the checkout counts, whether the
trust came from the switch or from the user's own flag. A later launch's trust isn't recorded, and trust in a folder the
user chose stays. A refused archive keeps the folder and the trust. Neither a launch nor a Delete fails because of it.
When Farhelm can't note what to remove later, the terminal says so and Grok starts with its trust.

This is Farhelm's only edit of trusted_folders.toml. It takes out that one folder, under the lock Grok takes, and keeps
the rest of the file. An entry saying the folder is not trusted stays, since that is the user's answer. A file in a form
Farhelm doesn't know is left alone.

Accepted gaps: removal is best effort. An entry Grok saved elsewhere stays: under another folder, as with `--cwd` in an
old session's flags, or in another Grok home that a wrapper sets. Once a checkout is recorded, removal takes the trust
Grok has for its folder by then, even if a later launch gave it.

Why: Farhelm can reuse the freed path for another repository, and Grok would then trust that one without asking, even
with the switch off by then.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::a_trusted_grok_checkout_records_what_archive_removes,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::a_launch_that_trusts_grok_asks_for_the_record,
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_a_checkout_removes_the_trust_grok_saved,
test:crates/farhelm-supervisor/src/agent_kind/grok/trust.rs::removal_takes_only_the_recorded_folder,
test:crates/farhelm-supervisor/src/agent_kind/grok/trust.rs::nothing_to_remove_is_success,
test:crates/farhelm-supervisor/src/agent_kind/grok/trust.rs::a_held_lock_or_an_unknown_format_changes_nothing, review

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

`UserPromptSubmit` and `Stop` may supply an exact path, as saved-record evidence, only for the selected UUID; they
cannot replace it or correct a child-first selection. Child-marked callbacks never select a top-level conversation.

enforced_by: test:crates/farhelm/src/hook.rs::grok_requires_ordering_only_for_session_start,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::enrichment_is_confined_to_the_selected_uuid

### R-AZTQ6: Grok ordering

A selection stores the callback's canonical RFC3339 timestamp in the locator. An equal repeat of the same UUID preserves
an established path and may fill an absent one. Enrichment must match the selected UUID. This locator transition is what
makes the order survive a supervisor restart. A recorded ancestor's correction is R-P5SW6.

Accepted: after the computer's clock is set back, a conversation that Grok starts or loads can carry an earlier time
than the stored one. Farhelm then refuses it as older, without telling the user, and Restart resumes the earlier
conversation, until Grok starts or loads a conversation with a later time than the stored one. Why: ordering reports by
arrival instead would risk accepting late ones.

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

### R-YA6QK: When Grok reports a `/new` or `/resume`

Grok Build 2.0.31 runs no hook on `/new` or `/clear`. It may send the new conversation's `SessionStart` with the next
prompt, when the user types `/resume` or another `/new` before one, or on exit. The left conversation's `SessionEnd`
arrives only at exit, with the same reason as an ordinary quit, so it can't tell Farhelm to withdraw the offer. Until
Farhelm admits a new selection, Restart resumes the conversation the user left. That conversation is still saved.

If Grok exits first, the left conversation stays the Restart target only if Farhelm admits no replacement. Grok
sometimes reports an empty conversation with a `SessionStart` as it quits after `/new`. That one has no records to
verify, so Restart is then unavailable, although the user never sent a prompt in it.

An admitted `SessionStart` withdraws the previous offer at once, before the new path is known, and the new UUID stays
pending until its records verify. This gap does not weaken validation of callbacks that do arrive.

Known defect, accepted for now: Grok Build 2.0.31 sends no `SessionStart` when `/resume` returns to a conversation its
process has already loaded, and a prompt there doesn't select it (R-J5WYD). So Restart keeps offering the conversation
the user left, however long they work in the other one, until Grok sends a `SessionStart` for another selection. Both
conversations are saved, and `/resume` reaches either. A `/resume` of a conversation the process hasn't loaded does send
one.

Letting a prompt select would fix the usual case, but Grok also sends a prompt by itself: one that was queued behind a
running turn when the user left with `/new`. Nothing in the event tells the two apart. A fix that guessed from how soon
the prompt came was built and dropped.

Why: no event Farhelm receives says that the conversation was left, and the `SessionStart` of an empty conversation on
exit looks like any other. If Grok starts to report the `/new` itself, this gap should go.

enforced_by: review
