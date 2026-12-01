+++
kind = "harness"
scope = "OpenCode: suggested models and bare-name prefixing, YOLO-only --auto, generic status"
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

### R-ZMSBZ: What OpenCode does not integrate

enforced_by: review
