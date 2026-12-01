+++
summary = "Everything pure the supervisor knows per agent harness: the kind seam and integration snapshot, argv/hook/locator grammar, record verification, screen readers (activity, permission footers, workspace trust), reporter assets, Claude workspace-trust edits, persistent hook files."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service/capture"]
implements = ["agent-integration","session-status-row","launch-agent-options","sessions-restart","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-custom","harness-shells","session-creation"]

[[owns]]
path = "crates/farhelm-supervisor/asset-js-tests/mock-child-process.mjs"
tag = "permanent"
reason = "JS tests of the reporter assets"

[[owns]]
path = "crates/farhelm-supervisor/asset-js-tests/omp-conversation.test.mjs"
tag = "permanent"
reason = "JS tests of the OMP reporter asset"

[[owns]]
path = "crates/farhelm-supervisor/asset-js-tests/scenarios.mjs"
tag = "permanent"
reason = "JS test scenarios for the reporter assets"

[[owns]]
path = "crates/farhelm-supervisor/assets/omp-conversation-v1.ts"
tag = "permanent"
reason = "frozen OMP reporter extension asset (session-held); crate assets dir"

[[owns]]
path = "crates/farhelm-supervisor/assets/pi-conversation-v1.ts"
tag = "permanent"
reason = "frozen Pi reporter extension asset (session-held); crate assets dir"

[[owns]]
path = "crates/farhelm-supervisor/src/agent_screen.rs"
tag = "move"
reason = "backend of the agent-screen capture scripts that produce the screen fixtures the readers are tested against; to src/agent_kind/"

[[owns]]
path = "crates/farhelm-supervisor/src/pi_extension.rs"
tag = "move"
reason = "materializes the Pi/OMP reporter assets a kind loads; per-harness, to src/agent_kind/ (later the harness crate)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/antigravity/1.5.13/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/antigravity/1.5.13/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-after-turn.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-after-turn.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-clear-hint.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-clear-hint.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-fresh.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/idle-fresh.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/unknown-model-picker.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/unknown-model-picker.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/unknown-transcript.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/unknown-transcript.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-derived-last-option.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-derived-last-option.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-permission.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-permission.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-question.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-question.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-derived-background-agents.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-derived-background-agents.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-thinking.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-thinking.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-tool-1.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-tool-1.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-tool-2.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285/working-tool-2.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-after-turn.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-after-turn.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-clear-hint.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-clear-hint.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-fresh.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/idle-fresh.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/unknown-model-picker.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/unknown-model-picker.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/unknown-transcript.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/unknown-transcript.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-permission.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-permission.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-question.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-question.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-compacting.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-compacting.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-thinking.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-thinking.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-tool-1.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-tool-1.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-tool-2.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296/working-tool-2.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-after-turn.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-after-turn.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-clear-hint.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-clear-hint.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-fresh.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/idle-fresh.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/unknown-model-picker.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/unknown-model-picker.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/unknown-transcript.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/unknown-transcript.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-permission.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-permission.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-question.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-question.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-compacting.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-compacting.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-thinking.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-thinking.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-tool-1.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-tool-1.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-tool-2.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/working-tool-2.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-after-turn.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-after-turn.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-derived-weekly-footer.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-derived-weekly-footer.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-fresh.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-fresh.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-recap.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/idle-recap.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/unknown-model-picker.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/unknown-model-picker.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-derived-last-option.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-derived-last-option.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-derived-trust-quit.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-derived-trust-quit.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-permission.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-permission.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-streaming.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-streaming.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-tool-1.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-tool-1.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-tool-2.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/working-tool-2.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-after-turn.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-after-turn.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-fresh.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-fresh.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-recap.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/idle-recap.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/unknown-model-picker.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/unknown-model-picker.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-streaming.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-streaming.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-tool-1.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-tool-1.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-tool-2.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/working-tool-2.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-24.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-24.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-40.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-40.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-workspace.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-workspace.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/idle-new.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/idle-new.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/idle-resumed.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/idle-resumed.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/waiting-trust.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/waiting-trust.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/working-echo.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/working-echo.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/working-thinking.title"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14/working-thinking.txt"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/claude/2.1.300-2026-10-15/not-yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/claude/2.1.300-2026-10-15/unreadable-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/claude/2.1.300-2026-10-15/yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/cursor/2026.10.14-0f9edde-2026-10-15/unreadable-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/cursor/2026.10.14-0f9edde-2026-10-15/yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/grok/1.0.52-2026-10-15/not-yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/grok/1.0.52-2026-10-15/yolo-help-menu.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/grok/1.0.52-2026-10-15/yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/muse/1.4.7-2026-10-15/not-yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/muse/1.4.7-2026-10-15/unreadable-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/muse/1.4.7-2026-10-15/yolo-status.txt"
tag = "permanent"
reason = "captured YOLO footers per vendor version for the screen_yolo latch; re-captured as a set"

[[owns]]
path = "docs/agent-screen-fixtures.md"
tag = "permanent"
reason = "re-capture procedure for the screens the readers test; stays in docs/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the generated manifest claims about 200 captured screen and status-line fixture files one by one (about 13.0 KB); the rules themselves are about 12 KB"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "one module holds every supervisor-side harness until the farhelm-harnesses crate exists; per-harness spec directories now would move twice"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "about 65 per-harness rules, many whose detail is a short addition or only enforcement; the summary runs over 29%"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "17 one-line rule summaries put the summary at 24% of the file, over the 15% share"
+++

# Agent kinds

What the rest of the supervisor, the launch shim and running sessions may rely on from the per-harness layer: what a
launch's placeholders become at spawn, which reporter surfaces stay frozen across versions, the files Farhelm owns in an
agent's configuration, and how the Claude trust edit behaves when it cannot run. The map of where each per-harness
answer lives is the module docs of `crates/farhelm-supervisor/src/agent_kind/mod.rs`; user-visible per-harness behavior
is in the harness parts.

## Summary

**Spawn-time arguments**

- R-V7NRR: At spawn `{farhelm_args}` becomes the declared kind's own arguments (asked for a start or a resume and never
  shown the command), and the kind's reporter settings are set on the agent process alone, after inherited reporter
  variables are scrubbed.
- R-B4ZCE: At spawn the supervisor fills `{cwd}` and the Codex trust markers in any launch that contains them, command
  launches included.
- R-9YE65: Antigravity's `{antigravity:trusted-cwd}` is filled only in a structured Antigravity launch's trust option
  and stays literal in a command launch.
- R-ZW5KV: Codex's `{farhelm_args}` always starts with `--no-daemon`, even when its hook is disabled or skipped.
- R-FMHBT: Every spawn re-expands the stored `{farhelm_args}`, so an existing Codex session gains `--no-daemon` at its
  next start, restart or resume; a running process keeps its old command.
- R-Y307A: A Goose resume carries no reporter argument, because Goose persists its reporter in the conversation; whether
  `FARHELM_GOOSE_REPORTER_ENABLED` may switch that reporter through the environment is undecided (open question).
- R-1555T: A custom agent uses the generic screen reader and gets no injected arguments or hook assets.
- R-A2G8C: The stored workspace-trust choice is applied to Claude launches by the supervisor's launch shim, as a
  best-effort settings edit.

**What running sessions hold across versions**

- R-4XC14: Goose's stored reporter declaration (extension `farhelm-reporter`, its `sh -c` command, the fallback to
  `farhelm` on `PATH`) is frozen, because Goose replays it on every resume.
- R-A3KJQ: Goose's persisted reporter command holds no credential or session identity; Pi loads a private extension from
  Farhelm's state directory on every launch.
- R-TA0BV: The Pi and OMP reporter invocations, the JSON their assets write to the hook, and the materialized asset
  files are frozen; a new asset version is published beside the old ones, never over them.
- R-YT575: The gated OMP asset is published as farhelm-conversation-v2.ts beside, never over, the gateless v1 file, with
  Pi's exact-bytes, private-file and no-follow rules.
- R-G6Q9K: Pi's stored `pi:` locator bytes, bounds and layout stay exactly as they are; OMP's `omp:` locator sits beside
  them in the same closed locator type.

**Records and hook files**

- R-G1VV8: The shared bounded record readers only verify exact reported files; they never discover a conversation.
- R-4RW2Y: Grok's Farhelm hook file is hooks/farhelm.json under `GROK_HOME` (SessionStart, UserPromptSubmit, Stop);
  Antigravity's is a Farhelm plugin under its config's `plugins/farhelm/` (SessionStart, Stop).
- R-DZ94T: The persistent hook command uses the stable `farhelm` forwarder without `--announce`, and the hook files hold
  no Farhelm token or session identity.

**Claude workspace trust**

- R-A1G8J: The Claude trust edit is skipped, with a terminal notice giving the reason, when `HOME` is unusable or a
  nonempty `CLAUDE_CONFIG_DIR` is relative; the launch continues.

## Rules

### R-V7NRR: What `{farhelm_args}` becomes

At spawn the supervisor replaces `{farhelm_args}` with the declared kind's own arguments
(`AgentIntegration::farhelm_args`, asked for a start or a resume and never shown the command). It puts that kind's
reporter settings in `LaunchSpec.env`, which the shim sets on the agent process alone, after scrubbing inherited
reporter variables.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/launch.rs::preparation_scrubs_inherited_authority_and_agent_gets_its_own

### R-B4ZCE: `{cwd}` and the Codex trust markers

The Codex trust markers are `{codex:trusted-cwd}` and `{codex:untrusted-cwd}`. They predate launch kinds and are filled
in any launch that contains one, a command launch included.

Why: a command copied from a composed Codex launch keeps working.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::cwd_fills_every_matching_slot_and_only_whole_elements,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_project_trust_uses_the_final_cwd_as_one_config_argument,
review

### R-9YE65: Antigravity's trust marker

A session's displayed command shows the marker as it is.

enforced_by:
test:crates/farhelm-proto/src/command_shell.rs::command_preserves_the_antigravity_trust_spelling_as_literal,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::antigravity_trust_encodes_the_canonical_cwd_as_one_argument

### R-ZW5KV: `--no-daemon` leads every Codex `{farhelm_args}`

Beyond R-07Q6M (Codex gets `--no-daemon` even with hooks off): the flag leads Codex's `{farhelm_args}` in every case,
including when its hook is disabled or skipped.

Why: a shared server keeps the environment of the client that started it, possibly another session's
`FARHELM_SESSION_ID` and `FARHELM_SESSION_TOKEN`, and its commands, hooks, MCP servers and helpers belong to that server
rather than to each attaching terminal client, which breaks Farhelm's session attribution and stop boundary. The flag is
passed explicitly because the hook flags keep Codex off the shared server only as a side effect, which does not hold
with hooks off and which a future Codex could change.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision

### R-FMHBT: Existing sessions gain the flag at their next spawn

This covers an agent session and a command session that declared Codex.

enforced_by: review

### R-Y307A: Goose's reporter on resume

Common ground: a fresh Goose launch gets its reporter as an argument; Goose persists that reporter in the conversation,
so a resume carries no reporter argument.

open-question: I0855.10 says "Goose is the one kind whose integration the environment still switches: its reporter is
persisted in the resumed session, so a resume carries no argument and only `FARHELM_GOOSE_REPORTER_ENABLED` turns it on
or off." P0128.11 says "Farhelm passes whatever turns its integration on as arguments, never through the environment",
and names no exception. Today the code does what I0855.10 says: both phases carry the reporter's environment even with
hooks disabled, and the code calls it the one accepted use of the environment to control integration. May the
environment switch Goose's reporter on resume? The other side is R-SRHNS. Old precedence, not a resolution: under
I0001.2 (now R-STXSN) the product spec governs observable behavior, which favours P0128.11's side (integration is never
switched through the environment).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::goose_injection_is_exact_for_fresh_and_resumed_launches, review

### R-1555T: Custom agents get nothing injected

`AgentKind::Custom` uses the generic screen reader and supplies no injected arguments and no hook assets.

enforced_by: review

### R-A2G8C: The shim applies the stored trust choice

The edit is the Claude trust edit in `crates/farhelm-supervisor/src/agent_kind/claude/trust.rs`; how it is frozen into
the launch is R-R9Z44.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_applies_saved_workspace_trust_before_exec

### R-4XC14: Goose's stored reporter declaration is frozen

The whole stored declaration is part of the surface newer Farhelm binaries keep accepting: the extension name
`farhelm-reporter`, its `sh -c 'exec "${FARHELM_GOOSE_REPORTER_EXE:-farhelm}" internal goose-hook'` command, and the
fallback to `farhelm` on `PATH`. Goose replays it on every resume, including a manual one long after the Farhelm session
is gone: Farhelm adds no reporter to a resumed launch and relies on that stored declaration, which reads Goose's own
`AGENT_SESSION_ID` as the conversation it reports.

Why: Goose replays the stored declaration on every resume, even manual ones long after the Farhelm session is gone.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::goose_injection_is_exact_for_fresh_and_resumed_launches, review

### R-A3KJQ: Goose's persisted command and Pi's extension

Beyond R-4XC14: the command persisted in Goose's conversation contains no credential and no session identity, and for a
manual Goose resume outside Farhelm it falls back to `farhelm` on `PATH`. Goose reuses that credential-free reporter on
resume. Pi loads a private static extension from Farhelm's state directory on every launch (R-EAW2W).

enforced_by: review

### R-TA0BV: The Pi and OMP reporter surface is frozen

The surface is the `internal hook --vendor pi|omp` invocations their assets spawn, the JSON those assets write to the
hook's stdin, and the materialized asset files a running launch loaded with `-e`.

Why: a running launch loaded the materialized asset with `-e` and keeps using it.

enforced_by: test:crates/farhelm-supervisor/src/pi_extension.rs::published_assets_are_pinned_to_their_names,
test:crates/farhelm-supervisor/src/pi_extension.rs::omp_gated_asset_publishes_beside_the_old_artifact, review

### R-YT575: Publishing the gated OMP asset

Beyond R-TA0BV: the gated OMP extension is materialized per vendor under Farhelm's state directory as
integrations/omp/farhelm-conversation-v2.ts, from `crates/farhelm-supervisor/assets/omp-conversation-v1.ts`. The
published name is versioned past the gateless v1 bytes and is published beside them, never over them. Materialization
follows the exact-bytes, private-file and no-follow rules of Pi's asset. OMP loads it with `-e <materialized path>` and
finds the reporter through `FARHELM_OMP_REPORTER_EXE`, which is scrubbed from preparation children like the Goose and Pi
reporter variables; its only consumer in support is the asset itself.

enforced_by: test:crates/farhelm-supervisor/src/pi_extension.rs::omp_gated_asset_publishes_beside_the_old_artifact,
test:crates/farhelm-supervisor/src/pi_extension.rs::omp_artifact_materializes_privately_and_refuses_collisions, review

### R-G6Q9K: One locator type, Pi's bytes unchanged

The durable locator is one `SessionLocator` type with a closed `LocatorVendor` enum, encoded and parsed per expected
vendor. Pi's `pi:` wire bytes, its bounds and its deny-unknown-fields layout are preserved exactly, because databases
already hold them; OMP's `omp:` prefix is added beside it (Claude's `claude:` locator is R-XT70F).

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::locator_round_trips_hostile_paths_and_controls_the_offer, review

### R-G1VV8: Record readers verify, never discover

Beyond R-H4XZZ and R-JY2D3: the shared bounded readers in `crates/farhelm-supervisor/src/agent_kind/records.rs` read
only the exact file a report named; no directory is searched for an identity.

enforced_by: review

### R-4RW2Y: Where the persistent hook files live

Beyond R-HR0F4 (these files belong to Farhelm): Grok's native TUI discovers the hook in hooks/farhelm.json under
`GROK_HOME` (by default ~/.grok/hooks/farhelm.json), and Farhelm sets up matcher groups for `SessionStart`,
`UserPromptSubmit` and `Stop`. Antigravity discovers plugin.json and hooks.json under ~/.gemini/config/plugins/farhelm/,
and Farhelm's plugin registers `SessionStart` and `Stop`. Existing callbacks in the shared ~/.gemini/config/hooks.json
still work.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_file_grok_bytes_use_the_supervisor_override,
test:crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs::persistent_hook_files_antigravity_update_each_file_independently,
review

### R-DZ94T: What the persistent hook files hold

The tracked launch supplies its credential in the environment.

Why: these callbacks also run outside Farhelm.

enforced_by: review

### R-A1G8J: When the Claude trust edit is skipped

Beyond R-AMEWY: an unset, empty, relative or unresolvable `HOME` skips the edit, even when `CLAUDE_CONFIG_DIR` is set. A
nonempty `CLAUDE_CONFIG_DIR` must also be absolute, or the edit is skipped. In each skip case the terminal notice gives
the reason and the shim continues the launch.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_rejects_unset_empty_and_relative_home,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_requires_an_absolute_config_override,
test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_skips_trust_when_home_is_unusable_or_is_the_working_directory
