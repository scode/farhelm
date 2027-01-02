+++
summary = "Everything pure the supervisor knows per agent harness: the kind seam and integration snapshot, argv/hook/locator grammar, record verification, screen readers (activity, permission footers, workspace trust), reporter assets, Claude workspace-trust edits, removal of Grok's saved trust, persistent hook files."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service/capture","crates/farhelm-terminal-emulator","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/store","crates/farhelm-common","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/service","crates/terminal-host","crates/farhelm-proto/src/grid","crates/farhelm-supervisor/src/hosts/terminal"]
implements = ["agent-integration","session-status-row","launch-agent-options","sessions-restart","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-omp","harness-goose","harness-pi","harness-cursor","harness-opencode","harness-custom","harness-shells","session-creation","notifications-notices","notifications-alerts","environments-credentials","direct-agents","process-cleanup","security"]
implements_rules = ["R-BZABV","R-S2GM6","R-D9RM5","R-1DHJ0","R-C34JG"]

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
path = "crates/farhelm-supervisor/tests/fixtures/screens/"
tag = "permanent"
reason = "captured agent screens the screen readers are tested against; re-captured as a set (docs/agent-screen-fixtures.md)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/status-lines/"
tag = "permanent"
reason = "captured permission-mode footers (YOLO, non-YOLO and unreadable) per vendor version and capture date for the footer readers; re-captured as a set"

[[owns]]
path = "docs/agent-screen-fixtures.md"
tag = "permanent"
reason = "re-capture procedure for the screens the readers test; stays in docs/"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "one module holds every supervisor-side harness until the farhelm-harnesses crate exists; per-harness spec directories now would move twice"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "70 rule summaries come to 11.0 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "19 rule summaries come to 3.6 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# Agent kinds

What the rest of the supervisor, the launch shim and running sessions may rely on from the per-harness layer: what a
launch's placeholders become at spawn, which reporter surfaces stay frozen across versions, the files Farhelm owns in an
agent's configuration, which keys submit a running-agent prompt, and how the Claude trust edit behaves when it cannot
run. The map of where each per-harness answer lives is the module docs of
`crates/farhelm-supervisor/src/agent_kind/mod.rs`; user-visible per-harness behavior is in the harness parts.

## Summary

**Spawn-time arguments**

- R-V7NRR: `{farhelm_args}` follows the declared harness and phase. The only command checks (R-7PZ55): Claude skips
  hooks for literal `--settings[=…]` before `--` past any agent wrapper (R-ESR6G). Declared Grok gets `--no-leader`
  unless it visibly picks a backend or the slot follows its `--` (R-SJG9F). Grok gets no instructions there or beside a
  visible rules option (R-ANJE2). Infer no YOLO, agent type or resume. Only the agent gets reporter settings after
  scrubbing. Direct agents lack `{farhelm_args}`.
- R-B4ZCE: At spawn fill `{cwd}` and Codex trust markers in all launches, commands included. Codex (Farhelm) gets a
  trusted `-c` override only when trust is on. Off adds no override. Codex itself can save a missing trust choice
  (R-ZED3J).
- R-9YE65: Antigravity's `{antigravity:trusted-cwd}` is filled only in a structured Antigravity launch's trust option
  and stays literal in a command launch.
- R-ZW5KV: Terminal Codex's `{farhelm_args}` always starts with `--no-daemon`. Codex (Farhelm) gets the flag in its
  argv.
- R-46AQ9: Terminal Codex's `{farhelm_args}` carries hooks, a structured launch's effort, trust and Guarded overrides
  and the custom endpoint a recipe or SSH host selects in a per-launch profile the shim writes before exec, only when
  non-empty; argv holds only `--no-daemon`, `--dangerously-bypass-hook-trust`, `--enable hooks` and `--profile <name>`.
- R-FMHBT: Terminal Codex gains `--no-daemon` when Start, Restart or Resume next expands `{farhelm_args}` (R-RA9ED).
  Running processes keep their command.
- R-Y307A: A Goose resume carries no reporter argument, because Goose persists its reporter in the conversation;
  `FARHELM_GOOSE_REPORTER_ENABLED` switches that reporter through the environment, R-SRHNS's one named exception.
- R-1555T: A custom agent uses the generic screen reader and gets no injected arguments or hook assets.
- R-A2G8C: The stored workspace-trust choice is applied to terminal Claude launches by the supervisor's launch shim as a
  best-effort settings edit. For Claude (Farhelm), require current trust and make no edit (R-83Q6H).

**What running sessions hold across versions**

- R-4XC14: Goose's stored reporter declaration (extension `farhelm-reporter`, its `sh -c` command, the fallback to
  `farhelm` on `PATH`) is frozen, because Goose replays it on every resume.
- R-A3KJQ: Goose's persisted reporter command holds no credential or session identity; Pi loads a private extension from
  Farhelm's state directory on every launch.
- R-TA0BV: Freeze the Pi and OMP reporter invocations and hook JSON and the private materialized files including the
  Claude (Farhelm) adapter. Publish new files beside the old ones. Keep driving every shipped adapter stdio version and
  retain golden fixtures for each.
- R-YT575: The gated OMP asset is published as farhelm-conversation-v2.ts beside, never over, the gateless v1 file, with
  Pi's exact-bytes, private-file and no-follow rules.
- R-G6Q9K: Pi's stored `pi:` locator bytes, bounds and layout stay exactly as they are; OMP's `omp:` locator sits beside
  them in the same closed locator type.

**Records and hook files**

- R-G1VV8: The shared bounded record readers verify only exact reported files and Grok's prescribed companion records
  (R-BJG3D). They never discover a conversation.
- R-4RW2Y: Grok's Farhelm hook file is hooks/farhelm.json under `GROK_HOME` (SessionStart, UserPromptSubmit, Stop);
  Antigravity's is a Farhelm plugin under its config's `plugins/farhelm/` (SessionStart, Stop).
- R-DZ94T: Persistent hooks use the session program (Mac versioned forwarder R-ND8DR, else supervisor binary R-CJJP4)
  without `--announce`. Files hold no Farhelm token or session identity.

**Running-agent prompt delivery (dormant)**

- R-D8ZF7: Supervisor terminal prompt routes share one per-kind strategy (Claude CR, Codex Tab, Running or Idle). The
  desktop app submits voice prompts with Enter for every terminal harness.

**Claude workspace trust**

- R-A1G8J: The terminal Claude trust edit is skipped, with a terminal notice giving the reason, when `HOME` is unusable
  or a nonempty `CLAUDE_CONFIG_DIR` is relative; the launch continues.

## Rules

### R-V7NRR: What `{farhelm_args}` becomes

Claude's check covers start, resume, declared commands and agent launches. Only the last skip `wrapper_prefix_words`
(R-85Y2P). Harnesses sharing a generic kind can differ (OpenCode). The shim scrubs inherited reporter variables before
`LaunchSpec.env` applies.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/launch.rs::preparation_scrubs_inherited_authority_and_agent_gets_its_own

### R-B4ZCE: `{cwd}` and the Codex trust markers

Fill `{codex:trusted-cwd}` and `{codex:untrusted-cwd}` for the final host directory even in copied commands. In terminal
Codex a stored `-c` marker outranks and matches the composed profile's trust (R-46AQ9).

Codex (Farhelm) gets only `-c` with the trusted marker when on, no override when off. Farhelm never edits saved trust.
Codex itself can save a missing choice before the first message in a writable thread with an explicit directory.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::cwd_fills_every_matching_slot_and_only_whole_elements,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_overrides_come_from_the_stored_selection_alone,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_project_trust_uses_the_final_cwd_as_one_config_argument,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::codex_direct_trust_uses_only_the_launch_directory,
review

### R-9YE65: Antigravity's trust marker

A session's displayed command shows the marker as it is.

enforced_by:
test:crates/farhelm-proto/src/command_shell.rs::command_preserves_the_antigravity_trust_spelling_as_literal,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::antigravity_trust_encodes_the_canonical_cwd_as_one_argument

### R-ZW5KV: `--no-daemon` leads every Codex `{farhelm_args}`

Even with hooks off or skipped (R-07Q6M), pass the flag explicitly. The helm puts it before `app-server` for Codex
(Farhelm). Hook flags only incidentally prevent sharing. A shared server owns commands, hooks, MCP servers and helpers
and keeps its first client's environment, possibly another session's `FARHELM_SESSION_ID` and `FARHELM_SESSION_TOKEN`.
That breaks attribution and Stop.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision

### R-46AQ9: Codex's per-launch profile

Only terminal Codex gets a profile (R-T7RS3), since Codex deprecated `-c`. The shim writes a generic
`LaunchSpec.profile`. Effort, trust and Guarded come solely from the stored selection (R-V7NRR). Older helm flags
outrank and match the profile except for the missing Guarded reviewer (R-ANTM3). Naming it by session and generation
keeps Restart paths unique.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_profile_carries_each_override_only_when_present,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_hooked_profile_composes_every_section_into_one_document,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_overrides_come_from_the_stored_selection_alone,
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting

### R-FMHBT: Existing sessions gain the flag at their next spawn

This covers terminal Codex agent sessions and command sessions that declared Codex. Legacy sessions (R-89EZQ) and Codex
(Farhelm) have no such placeholder.

enforced_by: review

### R-Y307A: Goose's reporter on resume

A fresh Goose launch gets its reporter as an argument; Goose persists that reporter in the conversation, so a resume
carries no reporter argument. Only `FARHELM_GOOSE_REPORTER_ENABLED` on the launched process turns the saved reporter on
or off, and both phases carry the reporter's environment even with hooks disabled. Goose is the one agent type whose
integration the environment switches: a named exception to R-SRHNS, forced by a resume that takes no arguments, not a
preferred mechanism. A nested Goose run inheriting the reporter can replace the Resume target (R-F0MC1, accepted).

Why: without the switch a resumed Goose's saved reporter could not be turned on or off at all.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::goose_injection_is_exact_for_fresh_and_resumed_launches, review

### R-1555T: Custom agents get nothing injected

`AgentKind::Custom` uses the generic screen reader and supplies no injected arguments and no hook assets.

enforced_by: review

### R-A2G8C: The shim applies the stored trust choice

The edit applies only to terminal Claude. Claude (Farhelm) requires current trust and makes no edit (R-83Q6H). The
terminal edit lives in `crates/farhelm-supervisor/src/agent_kind/claude/trust.rs`; how it is frozen into the launch is
R-R9Z44.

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

### R-TA0BV: The Pi and OMP reporters and Claude adapter are frozen

Pi and OMP keep using the files loaded with `-e`, their `internal hook --vendor pi|omp` invocations and stdin JSON.
Publish the Claude adapter with the same private, exact-byte checks. Use claude-v4.mjs for new launches and preserve
claude-v1.mjs, claude-v2.mjs and claude-v3.mjs for running sessions. Never sweep older versions at startup (R-A2BX8).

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

The shared bounded readers in `crates/farhelm-supervisor/src/agent_kind/records.rs` never search a directory for an
identity (R-H4XZZ, R-JY2D3). Only verification of the reported Grok UUID may use the companion records located relative
to the exact reported path (R-MJ1HM).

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

### R-D8ZF7: Prompt submit bytes per kind

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::prompt_strategies_pin_the_verified_submit_keys_and_supported_kinds

### R-A1G8J: When the Claude trust edit is skipped

For terminal Claude (R-AMEWY), an unset, empty, relative or unresolvable `HOME` skips the edit, even when
`CLAUDE_CONFIG_DIR` is set. A nonempty `CLAUDE_CONFIG_DIR` must also be absolute, or the edit is skipped. In each skip
case the terminal notice gives the reason and the shim continues the launch.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_rejects_unset_empty_and_relative_home,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_environment_requires_an_absolute_config_override,
test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_skips_trust_when_home_is_unusable_or_is_the_working_directory
