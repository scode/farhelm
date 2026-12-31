+++
summary = "The GUI's exhaustive per-harness and per-provider answers: marks and their geometry, identity colors, product names, command hints, status-line words, permission shield and words, persistent-hook agents, environment-provider wording."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/direct_agent","crates/gui/farhelm-gui/src/components"]
wire_depends = ["crates/farhelm-helm/src/launches"]
implements = ["harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-opencode","harness-custom","harness-shells","session-status-row","agent-integration","launch-agent-options","agent-cli-approvals","direct-agents"]
implements_rules = ["R-NHE74","R-ESR6G","R-YXP5M","R-RXD4A","R-QK6P5"]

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
path = "crates/gui/farhelm-gui/src/marks/LICENSES.txt"
tag = "move"
reason = "license notices of the vendored mark geometry; moves with marks.rs"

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

- R-XK5ZE: Use the run latch for terminals and the direct permission summary for direct sessions. Name the evidence
  separately from the launch. When the helm cannot order conflicting launches, show the amber question mark and explain
  the conflict in hover help, the accessible name and the summary card.

## Rules

### R-XK5ZE: What drives the shield

When launch records disagree and the helm cannot order them, show the amber question mark. Explain the conflict in hover
help, the accessible name and the summary card. Neither record establishes the current launch, and the conflict alone
says nothing about what the terminal showed or the agent reported. Once resolved, use the newest launch.

A direct summary distinguishes actual unrestricted root reports, accepted use, possible bypass and unknown access
(R-X3YRS). A stale row cannot establish green. For older direct sessions with just the legacy flag, describe possible
bypass without claiming an observation.

Beyond R-X3YRS (observed YOLO escalates the shield, and hover and screen-reader text name the observed mode): the
escalation reads the supervisor's run-scoped latch (`screen_yolo`), and the vendor's wording goes ahead of the existing
hover and screen-reader description. The latch's lifetime and wire field are the supervisor's rules.

A directly integrated agent with only the legacy flag has no status line: its latch is protocol evidence of a switch to
an unrestricted mode, either the agent's report of one or a switch the user asked for that was still unanswered when
output was lost or when the user stopped waiting for it, which the supervisor counts as made (R-X3YRS, R-2G0T3,
R-HCKBW). Its shield escalates the same way, and the sentence ahead of its description says only that the agent may have
run without permission checks, since the flag cannot say which case applies. The launch description after it is
unchanged, so a Guarded launch still reads as started Guarded. Whether an agent is directly integrated is its stream
kind (`AgentKind::stream_kind`), per R-48XTJ.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::disputed_launch_explains_the_warning_without_claiming_an_observation,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::status_line_evidence_escalates_the_shield_and_keeps_the_launch_described,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::protocol_evidence_escalates_a_direct_agents_shield_and_keeps_its_launch_described,
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::a_pushed_protocol_switch_redraws_a_direct_agents_row_as_yolo,
test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::a_direct_agents_card_adds_yolo_observed_and_keeps_its_guarded_launch,
review
