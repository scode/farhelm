+++
kind = "harness"
scope = "OpenCode: suggested models and bare-name prefixing, model selection through OPENCODE_CONFIG_CONTENT, YOLO-only --auto, --standalone to keep tool commands in their session, generic status"
+++

# OpenCode

OpenCode's launch choices and what Farhelm does not integrate for it. Built-in OpenCode agent launches have no stored
resume command (R-K14V2), and OpenCode's named starts gain no later plain Restart (R-XAP08).

## Summary

- R-HZN54: OpenCode's model is optional; when omitted, OpenCode's configured default is used.
- R-5Y3MN: For an explicit OpenCode model, Farhelm suggests seven `opencode/` Zen models (list in detail).
- R-DZD9X: OpenCode's custom model accepts a bare Zen name (passed as `opencode/<model>`) or `opencode/<model>`; any
  other provider prefix, or `opencode/` with no name, is refused for a launch. The launcher's model field and the helm's
  launch validation say to leave Model blank to use the model from the user's OpenCode configuration (R-HZN54; templates
  and command-line flags in detail).
- R-0G9ZE: For a newly composed launch with a chosen model, Farhelm sets only `OPENCODE_CONFIG_CONTENT` after any
  wrapper and exits before starting OpenCode (without printing its value) if that variable is already set, leaving Model
  blank on the ordinary path (guard/copy/inheritance details in detail).
- R-Y8VWY: OpenCode offers no effort choices; its only permission is YOLO (also when omitted), compiled to `--auto`,
  which auto-approves permissions not explicitly denied.
- R-G66Q2: On an updated supervisor, every new OpenCode launch gets `--standalone` through `{farhelm_args}` even with
  hooks off, without version probing or fallback retries; legacy launches and existing shared services keep old behavior
  (scope and wrapper compatibility in detail).
- R-ZMSBZ: OpenCode uses generic activity status with no hooks, conversation capture or resume, or waiting-state
  recognition.

## Rules

### R-HZN54: The default model

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_default_and_explicit_zen_model_keep_distinct_argv

### R-5Y3MN: Suggested models

Farhelm suggests `opencode/glm-5.3-flash`, `opencode/grok-4.5`, `opencode/grok-4.6`, `opencode/glm-5.3`,
`opencode/gpt-6-luna`, `opencode/gpt-6.2-sol` and `opencode/gpt-6.2-astra`.

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_suggestions_compile_without_implicit_options, review

### R-DZD9X: Custom model spellings

Either spelling of a suggested model is that OpenCode model, even where another harness offers the same bare name.

An ID with another provider prefix or no name after `opencode/` is invalid. The launcher refuses it under Model as soon
as the text is applied (R-BFTM7), and the helm refuses it in every launch it composes. Saving a template does not check
the provider (R-V8RAK). When a template or a command-line flag names a model that only other agents currently offer, the
catalog check answers first and says only that OpenCode does not offer it (R-94924, R-V8RAK). In the launcher, blank
means **Agent default**. Emptying the field alone keeps a model already chosen, so the refusal names that choice.

enforced_by: test:crates/farhelm-proto/src/launch.rs::builtin_model_ids_reject_bad_arguments_before_catalog_lookup,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_provider_refusal_clears_when_the_agent_accepts_it,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::a_saved_model_gets_the_same_check_before_catalog_ownership,
test:crates/farhelm-helm/src/launches.rs::opencode_accepts_both_spellings_of_names_other_harnesses_also_list,
test:crates/farhelm-helm/src/launches.rs::opencode_custom_qualification_preserves_one_literal_argument,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::bare_opencode_names_stay_opencode_models, review

### R-0G9ZE: Choosing a model without replacing inherited settings

For a newly composed launch with a chosen model, Farhelm supplies only the qualified model in `OPENCODE_CONFIG_CONTENT`
after any wrapper, and OpenCode's children can inherit it. If that variable is already set (even empty), Farhelm leaves
it alone and exits before starting OpenCode, telling the user to leave Model blank or unset the variable without
printing its contents. Once the guard runs, a conflict or missing OpenCode leaves the created session Exited. With Model
blank, Farhelm leaves the setting alone and uses the ordinary launch path. Farhelm edits neither vendor files nor saved
conversations. Copies keep the stored command, so an older one can still fail.

An inherited `OPENCODE_CONFIG_CONTENT` can hold explicit denials. Replacing it with the model alone could let OpenCode
auto-approve those actions (R-Y8VWY). The check belongs on the target host because the login shell or wrapper can set
the variable there.

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_default_and_explicit_zen_model_keep_distinct_argv,
test:crates/farhelm-helm/src/launches.rs::opencode_custom_qualification_preserves_one_literal_argument,
test:crates/farhelm-helm/src/launches.rs::opencode_model_guard_follows_the_wrapper_on_named_starts,
test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_forwards_the_selected_model_and_named_start,
test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_leaves_existing_configuration_to_an_omitted_model,
test:crates/farhelm/tests/e2e/structured_launches.rs::missing_opencode_only_exits_once_the_model_guard_runs,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/model_selection.rs::drift_opencode, review

### R-Y8VWY: No effort, YOLO only

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_refuses_an_unsupported_effort,
test:crates/farhelm-helm/src/launches.rs::opencode_suggestions_compile_without_implicit_options

### R-G66Q2: Tool commands stay in the session that requested them

On a host with an updated supervisor, every new OpenCode launch gets `--standalone` through `{farhelm_args}` even with
hooks off, including named starts, copies of older launch definitions and commands declaring OpenCode. Its tool commands
run under that session within the ordinary process cleanup limits. A command or wrapper must pass the flag where
OpenCode accepts it; an incompatible command, wrapper or OpenCode version outside the support window can fail visibly.
Farhelm neither probes the version nor retries without the flag. Legacy launches, running processes and existing shared
services keep their old behavior.

OpenCode 2.x can run commands through a shared background service. Stopping or deleting the session that started the
service can then end another session's commands (R-XEDC6). With `--standalone`, Stop and Delete cover the session's own
commands under R-6EZDQ.

The supervisor tests check argument placement and the launch test compares what the program receives with the stored
command. The opt-in drift test checks command ancestry and Stop with two live sessions. Review covers the support window
(R-J5SR4), incompatible commands and the upgrade exceptions.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/service/core.rs::opencode_shell_launches_keep_standalone_at_the_declared_slot,
test:crates/farhelm/tests/e2e/structured_launches.rs::opencode_forwards_the_selected_model_and_named_start,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs::opencode_requires_its_own_root_but_allows_nested_session_leaders,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs::drift_opencode, review

### R-ZMSBZ: What OpenCode does not integrate

enforced_by: review
