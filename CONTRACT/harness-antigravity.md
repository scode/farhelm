+++
kind = "harness"
scope = "Antigravity (TUI): model and effort choices, permission flags, waiting on trust question, trust via --settings, report admission and format fragility, opt-in hooks; experimental Antigravity (Farhelm): agy acp, protocol-applied choices, protocol waiting, capture and instructions"
+++

# Antigravity

Antigravity's launch choices, workspace trust and the Antigravity-specific rules of conversation tracking. Antigravity
comes as two agent types: Antigravity (TUI), Farhelm's ordinary integration of the `agy` terminal interface, and the
experimental Antigravity (Farhelm), which speaks the Agent Client Protocol (part `direct-agents`). Every rule outside
the Antigravity (Farhelm) section is about Antigravity (TUI). Hook setup (an opt-in shared with Grok) is in the
agent-integration part, the Farhelm plugin folder's ownership in the harness-grok part (R-HR0F4), and the cross-harness
Restart promises, including admission reading only the transcript's first record (R-JCVYT), in the sessions-restart
part.

## Summary

**Launch choices**

- R-EJJFQ: Antigravity (TUI) runs the `agy` CLI; the launcher suggests three Gemini models (list in detail) and accepts
  literal custom IDs, carried by `--model` and `--effort`.
- R-MM2GQ: All three Antigravity suggestions offer low, medium and high effort; Neon, Hydrogen and custom IDs also offer
  xhigh.
- R-GSEYX: Passing `--effort` without an explicit `--model` relies on Antigravity's saved model and may trigger an
  upstream startup warning or a refusal when the saved model does not accept effort; choosing an explicit model avoids
  both (accepted gap).
- R-BEGHB: Antigravity (TUI) defaults to Guarded (`--mode auto`; Antigravity falls back to its default mode when auto is
  unavailable); YOLO adds `--dangerously-skip-permissions`; Custom passes the user's flags.
- R-Q3RE3: Antigravity (TUI) initial prompts work for both fresh and named starts.
- R-DN4FH: With an initial prompt, the supervisor appends one attached `--prompt-interactive=<prompt>` argument to a
  fresh or named Antigravity (TUI) start.
- R-4HZX0: Antigravity (TUI) reports Waiting while its workspace trust question is visible and uses generic activity
  status otherwise.

**Workspace trust**

- R-RWNV7: Antigravity (TUI) has its own off-by-default trust switch for hosts that follow Settings.
- R-QVD9Y: Antigravity (TUI) trust is a per-launch `--settings` naming the canonical working directory (else the
  submitted path); it replaces the saved trust list for that process only.
- R-QSBGB: Custom permission options supplying `--settings` or `--settings=...` count as a trust override for the
  best-effort check.
- R-NGR72: Literal Command launches supply their own arguments; Farhelm adds no Antigravity trust argument to them.

**Conversation tracking**

- R-J9N9H: Antigravity (TUI) admission also requires the named transcript's first record to be an explicit user input.
- R-4TKCD: A missing, unreadable, unrecognized or over-64 KiB Antigravity first record leaves capture unchanged; a later
  main-conversation `Stop` can capture; unverified Stops are acknowledged quietly.
- R-3325K: If the Antigravity CLI changes its transcript format, all future reports can be refused without notification,
  leaving Restart on the last capture or unavailable (accepted).
- R-RFJAV: Choosing an Antigravity (TUI) conversation by ID still opens it directly.
- R-F9NYV: Farhelm's Antigravity hook always writes an empty JSON object and a newline to stdout, even when reporting
  fails.

**Antigravity (Farhelm)**

- R-GXK7M: Antigravity (Farhelm) is an experimental agent type that runs `agy acp`; it offers Antigravity (TUI)'s models
  and efforts, which the supervisor applies over the protocol rather than as flags.
- R-X38P6: Antigravity (Farhelm) defaults to Guarded, a protocol mode the supervisor sets; YOLO adds
  `--dangerously-skip-permissions`; it offers no Custom permission flags; a Wrapper prefix is kept. While the session is
  ready and idle the user can switch among the modes the agent offers. That never removes
  `--dangerously-skip-permissions`.
- R-JE2Q9: An Antigravity (Farhelm) initial prompt is the session's first protocol turn, and `--conversation <ID>` opens
  that conversation through the protocol's session resume or load.
- R-CGZ9J: Antigravity (Farhelm) reports Waiting exactly while a permission question or a form it asked over the
  protocol waits for the user, and its conversation is captured and resumed natively over the protocol.
- R-C30Z4: Antigravity (Farhelm) receives Farhelm's instructions through `_meta.antigravity.systemPrompt.append`; it
  gets no persistent hooks and no `--settings` trust, and Settings offers no switch for either.
- R-7SXR6: Antigravity (Farhelm) takes a prompt while a turn is open: the prompt ends the open turn as overtaken (not
  normally finished), and commands the agent left running keep running into the new turn (exceptions in detail).
  Cancelling a turn also ends those commands. Stop turn's help and the cancelled turn's line say that commands from
  earlier turns may stop, without claiming that a particular one did.

## Rules

### R-EJJFQ: The `agy` CLI and its models

The launcher suggests `gemini-4-neon`, `gemini-4-carbon` and `gemini-4-hydrogen`.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation

### R-MM2GQ: Effort per model

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation

### R-GSEYX: Effort with no model chosen

When the launcher's Model is left on Agent default and an effort is chosen, Farhelm still passes `agy` the
`--effort <level>` option with no `--model`, so Antigravity applies the effort to whichever model it has saved.
Antigravity can print a warning at startup that the effort is not supported for the current model even when it then
applies the effort once its models have loaded, and it refuses the effort when the saved model is one of its
Orchestrator models, which do not take one: it prints the same warning and ignores the flag, and the session still
starts. Choosing a model in the launcher avoids both. Farhelm keeps this launch as it is rather than refusing it or
adding a model: with a saved model that takes an effort, it works as asked.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation,
review

### R-BEGHB: Antigravity permissions

enforced_by: test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv,
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation,
review

### R-Q3RE3: Initial prompts

enforced_by: test:crates/farhelm-proto/src/launch.rs::initial_prompt_arguments_preserve_literal_text_for_each_harness

### R-DN4FH: The initial prompt's argument

The value is attached to the option, as exactly one argument.

Why: attaching the value keeps leading dashes in the prompt from being parsed as options.

enforced_by: test:crates/farhelm-proto/src/launch.rs::initial_prompt_arguments_preserve_literal_text_for_each_harness,
review

### R-4HZX0: Waiting on the trust question

The supervisor's screen reader recognizes Antigravity's workspace trust menu as Waiting; on every other screen it uses
the generic activity classifier.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::antigravity_reads_only_the_current_trust_menu

### R-RWNV7: Antigravity's trust switch

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::trust_agents_are_listed_at_their_own_numbers, review

### R-QVD9Y: Trust through `--settings`

The argument's value is a whole-argument trust placeholder (R-9YE65). The supervisor fills it with a JSON settings
object naming the canonical working directory on the session's host when it can be resolved and represented as text, and
otherwise uses the submitted spelling. The argument leaves the settings file alone.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::antigravity_trust_encodes_the_canonical_cwd_as_one_argument,
test:crates/farhelm-helm/src/workspace_trust.rs::antigravity_trust_preserves_custom_settings_and_positional_words,
review

### R-QSBGB: `--settings` in Custom permissions

Beyond R-6CA7Y (for Custom permission flags, Farhelm best-effort detects trust overrides and then skips its own trust
argument): for Antigravity, Custom options supplying `--settings` or `--settings=...` are among the overrides that check
recognizes.

enforced_by:
test:crates/farhelm-helm/src/workspace_trust.rs::antigravity_trust_preserves_custom_settings_and_positional_words

### R-NGR72: No trust argument on Command launches

enforced_by: test:crates/farhelm-helm/src/workspace_trust.rs::no_trust_policy_preserves_literal_command_words,
test:crates/farhelm-proto/src/command_shell.rs::command_preserves_the_antigravity_trust_spelling_as_literal

### R-J9N9H: The first record must be user input

Why: a subagent in the same Antigravity process uses the same events.

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::antigravity_manual_hook_captures_and_restart_passes_the_conversation,
review

### R-4TKCD: A first record Farhelm cannot use

A missing or unreadable transcript file, an unrecognized first record, or a first record over the 64 KiB read limit
leaves capture as it was. A later main-conversation `Stop` can capture the conversation once the record is readable.

enforced_by: review

### R-3325K: Transcript format changes

A CLI format change can leave the last capture in place without a user notification.

enforced_by: review

### R-RFJAV: Named starts open directly

A named start opens the chosen conversation directly, regardless of transcript verification.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation,
review

### R-F9NYV: The hook always answers

enforced_by:
test:crates/farhelm/tests/e2e/hook_identity.rs::antigravity_hook_writes_json_on_early_exit_and_write_failure,
test:crates/farhelm/tests/e2e/hook_identity.rs::antigravity_hook_writes_json_after_a_stdin_timeout

### R-GXK7M: `agy acp` and its shared models

The wire and CLI word is `antigravity-acp` and the display name `Antigravity (Farhelm)`. Antigravity (TUI) stays the
only agent type that owns the Gemini model IDs and families without a prefix (R-CYK8Y): choosing one of them alone picks
Antigravity (TUI).

enforced_by: test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data,
test:crates/farhelm-proto/src/launcher.rs::a_direct_variant_shares_its_drivers_models_without_owning_them,
test:crates/farhelm-proto/src/launch.rs::antigravity_acp_borrows_antigravity_models_and_is_experimental,
test:crates/farhelm-proto/src/launch.rs::antigravity_acp_has_its_hyphenated_wire_word

### R-X38P6: Antigravity (Farhelm) permissions

A running session's mode can change only as `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-3CZP5, allows. A
mode choice leaves the launch's permission bypass in place.

Guarded adds no flag: the supervisor sets the agent's protocol mode once the session starts. The agent's own permission
questions arrive over the protocol and are answered in the session's surface.

enforced_by: test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data,
review

### R-JE2Q9: Initial prompts and named starts over the protocol

Neither the prompt nor the conversation ID is a CLI argument, so neither needs quoting rules of its own.

enforced_by: test:crates/farhelm-helm/src/launches.rs::antigravity_acp_compiles_to_agy_acp_with_choices_as_launch_data,
review

### R-CGZ9J: Waiting and capture over the protocol

No screen reader is involved: a permission request, or a form the agent asks the user to fill in
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-FW5K0), is Waiting until it is answered or withdrawn. An
agent that ended, failed or cannot be reached reads as that instead (R-N0Z5E there). A question the agent only writes in
its reply is ordinary text and never makes the session Waiting.

enforced_by:
test:/crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_waiting_form_reads_as_waiting_until_it_is_settled,
review

### R-C30Z4: Instructions without hooks

`FARHELM_AGENT_INSTRUCTIONS=off` withholds the instructions here too (R-ANJE2). Antigravity (Farhelm) needs no hook
setup and no workspace-trust setup, and Settings offers neither for it.

enforced_by: review

### R-7SXR6: Prompts during a turn

While only commands the agent left running hold its turn open, the session shows the turn as working and Running
(accepted gap). Cancelling the turn, with Escape or Ctrl+C, also ends those commands. Farhelm says so in Stop turn's
help and on the cancelled turn's line. The end of a turn does not say which commands stopped, so neither names one. This
adds no question. Antigravity doesn't report when it reads such a prompt, so the prompt says that Farhelm can't confirm
it until later output does (R-P2FZ3, R-ACCKR). While a permission request or a form is waiting for the user, or after a
cancel has been sent on the open turn and before that turn finishes, a prompt waits as for any agent. Prompts that
waited go as one, ending the open turn once. A message starting with one of Antigravity's own commands goes by itself,
and those behind it wait for its turn to end or for the next message (R-ACCKR).

enforced_by:
test:/crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_during_a_turn_ends_it_and_goes_at_once_to_an_agent_that_takes_one,
test:/crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_cannot_report_supersession,
test:/crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent,
test:/crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::prompts_wait_behind_a_form_and_follow_its_answer,
test:/crates/farhelm/tests/e2e/direct_agents.rs::a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over,
test:/crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::cancelling_after_a_mid_turn_prompt_ends_the_carried_commands,
test:/crates/farhelm/tests/e2e/direct_agents.rs::cancelling_a_turn_ends_the_commands_a_mid_turn_prompt_carried,
test:/crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::stop_turn_help_warns_about_commands_from_earlier_turns,
test:/crates/gui/farhelm-gui/src/direct_agent/transcript.rs::turn_boundaries_only_draw_an_empty_or_an_exceptional_end,
review
