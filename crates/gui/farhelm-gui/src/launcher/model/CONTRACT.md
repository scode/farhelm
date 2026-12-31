+++
summary = "Launcher model field ordering, filtering, and shared model-filter rules used by the template editor."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/launcher/search","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/layers"]
implements = ["launch-agent-options","agent-cli-launch","desktop-chrome-and-ui","direct-agents","harness-grok","harness-opencode","launcher-composer","templates","keyboard-focus"]
implements_rules = ["R-G9KB0","R-P2EH0","R-QH32R","R-07RYQ","R-XCQ5R","R-NJ651","R-P8CTX","R-5BEXS","R-RXD4A"]

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/model.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/model_tests.rs"
tag = "move"
reason = "model field tests; belongs with launcher/model"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs"
tag = "move"
reason = "typed model text tests; belongs with launcher/model"

[[owns]]
path = "crates/gui/farhelm-gui/src/launcher/view/model_field.rs"
tag = "move"
reason = "model field view; belongs with launcher/model"
+++

# Launcher model field: contract

What the launcher and the template editor rely on from the model filter and row ordering.

## Summary

**The model filter**

- R-6S398: The model field orders selectable rows by generation, then agent order and catalog row order; the template
  editor's model buttons use the same filter.

## Rules

### R-6S398: Model row order

enforced_by: review
