+++
kind = "harness"
scope = "OpenCode: suggested models and bare-name prefixing, YOLO-only --auto, --standalone to keep tool commands in their session, generic status"
+++

# OpenCode

OpenCode's launch choices and what Farhelm does not integrate for it. OpenCode has no stored resume command (R-K14V2)
and its named starts gain no later plain Restart (R-XAP08).

## Summary

- R-HZN54: OpenCode's model is optional; when omitted, OpenCode's configured default is used.
- R-5Y3MN: For an explicit OpenCode model, Farhelm suggests seven `opencode/` Zen models (list in detail).
- R-DZD9X: OpenCode's custom model accepts a bare Zen name (passed as `opencode/<model>`) or `opencode/<model>`; any
  other provider prefix is refused.
- R-Y8VWY: OpenCode offers no effort choices; its only permission is YOLO (also when omitted), compiled to `--auto`,
  which auto-approves permissions not explicitly denied.
- R-G66Q2: On a host with an updated supervisor, every new OpenCode launch gets `--standalone` through `{farhelm_args}`
  even with hooks off, including named starts, copies of older launch definitions and commands declaring OpenCode. Its
  tool commands run under that session within the ordinary process cleanup limits. A command or wrapper must pass the
  flag where OpenCode accepts it. An incompatible command, wrapper or OpenCode version outside the support window can
  fail visibly. Farhelm neither probes the version nor retries without the flag. Legacy launches, running processes and
  existing shared services keep their old behavior.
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

enforced_by:
test:crates/farhelm-helm/src/launches.rs::opencode_accepts_both_spellings_of_names_other_harnesses_also_list,
test:crates/farhelm-helm/src/launches.rs::opencode_custom_qualification_preserves_one_literal_argument,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::bare_opencode_names_stay_opencode_models, review

### R-Y8VWY: No effort, YOLO only

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_refuses_an_unsupported_effort,
test:crates/farhelm-helm/src/launches.rs::opencode_suggestions_compile_without_implicit_options

### R-G66Q2: Tool commands stay in the session that requested them

OpenCode 2.x can run commands through a shared background service. Stopping or deleting the session that started the
service can then end another session's commands (R-XEDC6). With `--standalone`, Stop and Delete cover the session's own
commands under R-6EZDQ.

The supervisor tests check argument placement and the launch test compares what the program receives with the stored
command. The opt-in drift test checks command ancestry and Stop with two live sessions. Review covers the support window
(R-J5SR4), incompatible commands and the upgrade exceptions.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/service/core.rs::opencode_shell_launches_keep_standalone_at_the_declared_slot,
test:crates/farhelm/tests/e2e/structured_launches.rs::structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs::opencode_requires_its_own_root_but_allows_nested_session_leaders,
test:crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs::drift_opencode, review

### R-ZMSBZ: What OpenCode does not integrate

enforced_by: review
