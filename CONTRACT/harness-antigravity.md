+++
kind = "harness"
scope = "Antigravity: model and effort choices, permission flags, waiting on trust question, trust via --settings, report admission and format fragility, opt-in hooks"
+++

# Antigravity

Antigravity's launch choices, workspace trust and the Antigravity-specific rules of conversation tracking. Hook setup
(an opt-in shared with Grok) is in the agent-integration part, the Farhelm plugin folder's ownership in the harness-grok
part (R-HR0F4), and the cross-harness Restart promises, including admission reading only the transcript's first record
(R-JCVYT), in the sessions-restart part.

## Summary

**Launch choices**

- R-EJJFQ: Antigravity runs the `agy` CLI; the launcher suggests three Gemini models (list in detail) and accepts
  literal custom IDs, carried by `--model` and `--effort`.
- R-MM2GQ: All three Antigravity suggestions offer low, medium and high effort; Neon, Hydrogen and custom IDs also offer
  xhigh.
- R-GSEYX: Passing `--effort` without an explicit `--model` relies on Antigravity's saved model and may trigger an
  upstream startup warning or a refusal when the saved model does not accept effort; choosing an explicit model avoids
  both (accepted gap).
- R-BEGHB: Antigravity defaults to Guarded (`--mode auto`; Antigravity falls back to its default mode when auto is
  unavailable); YOLO adds `--dangerously-skip-permissions`; Custom passes the user's flags.
- R-Q3RE3: Antigravity initial prompts work for both fresh and named starts.
- R-DN4FH: With an initial prompt, the supervisor appends one attached `--prompt-interactive=<prompt>` argument to a
  fresh or named Antigravity start.
- R-4HZX0: Antigravity reports Waiting while its workspace trust question is visible and uses generic activity status
  otherwise.

**Workspace trust**

- R-RWNV7: Antigravity has its own off-by-default trust switch for hosts that follow Settings.
- R-QVD9Y: Antigravity trust is a per-launch `--settings` naming the canonical working directory (else the submitted
  path); it replaces the saved trust list for that process only.
- R-QSBGB: Custom permission options supplying `--settings` or `--settings=...` count as a trust override for the
  best-effort check.
- R-NGR72: Literal Command launches supply their own arguments; Farhelm adds no Antigravity trust argument to them.

**Conversation tracking**

- R-J9N9H: Antigravity admission also requires the named transcript's first record to be an explicit user input.
- R-4TKCD: A missing, unreadable, unrecognized or over-64 KiB Antigravity first record leaves capture unchanged; a later
  main-conversation `Stop` can capture; unverified Stops are acknowledged quietly.
- R-3325K: If the Antigravity CLI changes its transcript format, all future reports can be refused without notification,
  leaving Restart on the last capture or unavailable (accepted).
- R-RFJAV: Choosing an Antigravity conversation by ID still opens it directly.
- R-F9NYV: Farhelm's Antigravity hook always writes an empty JSON object and a newline to stdout, even when reporting
  fails.

## Rules

### R-EJJFQ: The `agy` CLI and its models

The launcher suggests `gemini-4-neon`, `gemini-4-carbon` and `gemini-4-hydrogen`.

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation

### R-MM2GQ: Effort per model

enforced_by:
test:crates/farhelm-helm/src/launches.rs::antigravity_catalog_and_compiler_preserve_model_effort_and_conversation

### R-GSEYX: Effort with no model chosen

When the launcher's Model is left on Harness default and an effort is chosen, Farhelm still passes `agy` the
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
