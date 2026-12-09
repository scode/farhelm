+++
summary = "The GUI's exhaustive per-harness and per-provider answers: marks and their geometry, identity colors, product names, status-line words, permission shield and words, persistent-hook agents, environment-provider wording."
depends = ["crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components"]
implements = ["harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-opencode","harness-custom","harness-shells","session-status-row","agent-integration","launch-agent-options","agent-cli-approvals"]

[[owns]]
path = "crates/gui/farhelm-gui/src/harness.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/hook_setup.rs"
tag = "move"
reason = "which agents allow persistent conversation hooks (per-harness answer); belongs in harness/"

[[owns]]
path = "crates/gui/farhelm-gui/src/marks.rs"
tag = "move"
reason = "harness mark geometry; belongs in harness/marks.rs (later in the farhelm-harnesses crate)"

[[owns]]
path = "crates/gui/farhelm-gui/src/marks/goose.svgpath"
tag = "move"
reason = "vendored mark geometry; moves with marks.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/marks/openai-blossom.svgpath"
tag = "move"
reason = "vendored mark geometry; moves with marks.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/permission.rs"
tag = "move"
reason = "the permission shield classification shared by rows and approval cards; belongs in harness/permission.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/permission/words.rs"
tag = "move"
reason = "per-harness permission and effort wording; moves with permission.rs"

[[owns]]
path = "docs/harness-marks.md"
tag = "permanent"
reason = "mark geometry procedure AGENTS.md names for marks.rs; stays in docs/"
+++

# Per-harness answers in the GUI: contract

The GUI's exhaustive per-harness and per-provider answers: harness marks and their geometry, identity colors, product
names, status-line words, the permission shield and its words, which agents allow persistent hooks, and
environment-provider wording. The code lives in claimed files until it moves here; the per-harness map in
`crates/farhelm-supervisor/src/agent_kind/mod.rs` ("How the GUI shows it") says where each answer goes, and
`docs/harness-marks.md` governs mark geometry.

## Summary

- R-XK5ZE: Beyond R-X3YRS, the shield's escalation reads the supervisor's run-scoped `screen_yolo` latch, and the
  vendor's observed-mode wording goes ahead of the existing hover and screen-reader description.

## Rules

### R-XK5ZE: The observed-YOLO latch drives the shield

Beyond R-X3YRS (observed YOLO escalates the shield, and hover and screen-reader text name the observed mode): the
escalation reads the supervisor's run-scoped latch (`screen_yolo`), and the vendor's wording goes ahead of the existing
hover and screen-reader description. The latch's lifetime and wire field are the supervisor's rules.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::status_line_evidence_escalates_the_shield_and_keeps_the_launch_described,
review
