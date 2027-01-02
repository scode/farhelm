+++
summary = "Directly integrated agents in the supervisor: the runtime that drives an agent host and speaks the agent's protocol (ACP for Antigravity, app-server for Codex, the Node SDK adapter for Claude), status derivation, checkpoints readable forever, write-ahead delivery of what the user does, the bounded transcript, pending permission requests and question forms across reconnects, viewers served a snapshot and live events, prompts delivered by other agents; and the lifecycle side: re-adoption across supervisor restarts, Restart, Stop, Delete, protocol capture and the agent-host orphan reclaim."
depends = ["crates/farhelm-common","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/core/host_handover","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/agent-host","crates/terminal-host"]
implements = ["direct-agents","environments-credentials","agent-integration","agent-cli-launch","session-status-row","terminal-core","sessions-restart","sessions-lifecycle","sessions-delete","durability-and-upgrades","harness-antigravity","harness-codex","harness-claude","launch-agent-options","session-creation","process-cleanup","notifications-alerts","checkouts","destructive-consent","host-operation-waits","hosts-provisioning","session-view"]
implements_rules = ["R-CRBR1", "R-CH7N8", "R-07RYQ", "R-G9KB0", "R-1E79V", "R-0NRH2", "R-AM9XZ", "R-27FD6", "R-FEC0R"]

[[owns]]
path = "crates/farhelm-supervisor/src/direct_agent.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-supervisor/src/service/direct_stream.rs"
tag = "move"
reason = "direct-agent attachment sender and input side; to src/direct_agent/ once it reaches the supervisor core through a narrow interface (uses super::core::Supervisor and the attachment machinery today), as grid_stream.rs"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/direct_agents.rs"
tag = "permanent"
reason = "the lifecycle side of direct agents (start, launch record, re-adoption, Restart, Delete's host end, protocol capture, orphan reclaim); a child of service::core because it works on the Supervisor's private state, as host_launch and host_handover do for terminal hosts"

[[owns]]
path = "crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs"
tag = "permanent"
reason = "supervisor-level tests of direct-agent sessions (attach, input, prompt delivery, status); live beside the other service::core tests"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/initial.blob"
tag = "permanent"
reason = "checkpoint format 1 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/initial.view.json"
tag = "permanent"
reason = "checkpoint format 1 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 1 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 1 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why; R-PS4ZX's meta and plan updates left out of the transcript; R-ZE9PQ's turn uncertainty on the active turn)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 1 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 1 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 1 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v1/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 1 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/initial.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/initial.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why; R-PS4ZX's meta and plan updates left out of the transcript; R-ZE9PQ's turn uncertainty on the active turn)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-PS4ZX's meta and plan updates left out of the transcript; R-AE47K's older turn finishes read without a time)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 2 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 2 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-PS4ZX's meta and plan updates left out of the transcript)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-PS4ZX's meta and plan updates left out of the transcript)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-PS4ZX's meta and plan updates left out of the transcript; R-AE47K's older turn finishes read without a time)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/initial.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/initial.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why; R-PS4ZX's meta and plan updates left out of the transcript; R-ZE9PQ's turn uncertainty on the active turn)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 3 golden (permanent surface; never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v3/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 3 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-AE47K's older turn finishes read without a time)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/initial.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/initial.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why; R-ZE9PQ's turn uncertainty on the active turn)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/switched.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/switched.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/pending.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/pending.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/fallback.blob"
tag = "permanent"
reason = "checkpoint format 4 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v4/fallback.view.json"
tag = "permanent"
reason = "checkpoint format 4 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/initial.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/initial.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/switched.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/switched.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/pending.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/pending.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/fallback.blob"
tag = "permanent"
reason = "checkpoint format 5 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v5/fallback.view.json"
tag = "permanent"
reason = "checkpoint format 5 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/initial.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/initial.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/switched.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/switched.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/pending.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/pending.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/fallback.blob"
tag = "permanent"
reason = "checkpoint format 6 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v6/fallback.view.json"
tag = "permanent"
reason = "checkpoint format 6 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/clear-configuring.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/clear-configuring.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/clear-opening.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/clear-opening.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/initial.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/initial.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/mid-turn.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/mid-turn.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/prompt-ids.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/prompt-ids.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/restart-carried.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/restart-carried.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/restart-plan.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/restart-plan.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/switched.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/switched.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/pending.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/pending.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/fallback.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/fallback.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view (never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/after-gap.blob"
tag = "permanent"
reason = "checkpoint format 7 golden (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v7/after-gap.view.json"
tag = "permanent"
reason = "checkpoint format 7 golden's expected view; never regenerated, edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v8/"
tag = "permanent"
reason = "checkpoint format 8 goldens and their expected views (permanent surface, never regenerated); a view is edited by hand where a later rule changes how the frozen blob is shown (R-2G0T3's refusing-only options and the warning saying why)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v9/"
tag = "permanent"
reason = "checkpoint format 9 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v10/"
tag = "permanent"
reason = "checkpoint format 10 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v11/"
tag = "permanent"
reason = "checkpoint format 11 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v12/"
tag = "permanent"
reason = "checkpoint format 12 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v13/"
tag = "permanent"
reason = "checkpoint format 13 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v14/"
tag = "permanent"
reason = "checkpoint format 14 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v15/"
tag = "permanent"
reason = "checkpoint format 15 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v16/"
tag = "permanent"
reason = "checkpoint format 16 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v17/"
tag = "permanent"
reason = "checkpoint format 17 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v18/"
tag = "permanent"
reason = "checkpoint format 18 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v19/"
tag = "permanent"
reason = "checkpoint format 19 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v20/"
tag = "permanent"
reason = "checkpoint format 20 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v21/"
tag = "permanent"
reason = "checkpoint format 21 goldens and their expected views (permanent surface, never regenerated)"

[[owns]]
path = "crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v22/"
tag = "permanent"
reason = "checkpoint format 22 goldens and their expected views (permanent surface, never regenerated)"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "16 consumer rules across status, checkpoints, write-ahead delivery, permissions, protocol and viewers come to ~3.7 KB, over the 2.5 KB summary cap for a module CONTRACT"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "sixteen rules for a runtime other modules consume, whose details state the bounds and exceptions they rely on: status precedence, checkpoint formats and slot, write-ahead delivery, refused requests, the snapshot's prompt-queue and permission budgets, what a conversation clear keeps and resets, and when a prompt goes during a turn"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "The rules for saving a conversation, recovering it on adoption and explaining failures share the same evidence, including what a replacement viewer can see and which prompts remain queued. Their detail and test references exceed 20 KB."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "The 12 rules exceed the 3 KB summary limit because recovery, Delete and startup reclaim each need to spell out when Farhelm can identify a process and what it can safely do next."
+++

# Directly integrated agents in the supervisor

A directly integrated agent (Antigravity (Farhelm) first) runs in an agent host (`crates/agent-host`), a process of
Farhelm's own that owns the agent's standard streams. The supervisor's runtime for the session connects to that host,
speaks the agent's protocol over its stdin and stdout, and turns what the agent does into the direct-agent stream
(`crates/farhelm-proto/src/direct_agent`). Everything the runtime must remember across its own restarts it stores in the
host as a checkpoint. Launching, stopping, restarting and deleting such a session are the lifecycle verbs'; this module
is the runtime they start, the stream it serves, and the direct agent's side of each verb
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs`).

## Summary

**Status**

- R-N0Z5E: An accepted manual compaction counts as running work even without a prompt turn. Waiting still takes
  precedence. A passive context reading alone adds no work. Status comes from the runtime (Waiting, Running, Idle,
  Exited, Error on setup/protocol/guard failure even after exit; provisional Unknown while an open runtime cannot tell
  whether the agent runs, a recorded exit included, unless a failure, an interruption or an exit from before a restart
  of the computer is recorded, or its core witnessed the exit; Unknown while closed without permanent refusal unless a
  durable exit, interruption or failure is recorded; and authoritative Unknown once refused for good or until a later
  launch found after a restore first reports (in memory, second-restart gap in detail), unless Error applies (a gone
  host reads Exited); Stop while starting, `agent_ended`, and R-BDDCN precedence in detail). A pending permission or
  blocking form takes precedence over Running. Report confirmed background work separately even while Waiting (accepted
  Codex and Claude child-permission gap in detail), and incomplete coverage separately again. After a failed start send
  only ACP permission cancellations, form cancellations and unsupported-request errors (R-FW5K0, R-GB1W8), Codex and
  Claude refusals, targeted containment interrupts and the interrupt on a Claude mode conflict (detail).
- R-KS6WW: `terminal_missing` is set once nothing serves the agent's host or no runtime runs for it.
- R-8SQ2T: Stdout closing with no exit within five seconds is an Error quoting stderr, unless the run already failed;
  stderr closing is not. When a ready agent with no Error exits with a nonzero code or a signal, and not because the
  user chose Stop, Restart or Delete, an error notice just before `Exited` quotes the last stderr lines it wrote since
  it became ready, if any. While starting, nonblank stderr lines show as checkout-preparation notices in the bounded
  transcript (R-PS4ZX). Stderr is shown without ANSI color and cursor codes or text overwritten after a carriage return
  (R-07RYQ).

**Checkpoints**

- R-AE47K: Every checkpoint format, a launch's initial one included, stays readable by every later supervisor. Each
  format keeps golden blobs adopted under test. Format 11 adds Codex alongside ACP and keeps format 10's prompt record,
  list and delivery evidence. Supply stable item IDs and revisions for unkeyed replies and thoughts (field checks, older
  prompts and derived IDs in detail). Keep Codex's pending decisions, exact proposals and linked workers across
  adoption. Save recovery bounds and correlation without saving raw history. Format 12 keeps Codex switch checks and
  their deadlines and both sets of MCP startup failures. Settle an accepted format 11 switch after replay (detail).
  Format 13 adds optional Codex context for the current run, conversation and model. Refuse the field under earlier
  headers even if null. Discard an unusable reading without losing the session. Preserve whether lost output or an early
  resumed goal could hide a turn-only reroute. Refuse this flag under earlier headers even if false or null (detail).
  Format 14 adds optional run-scoped permission history. Format 15 adds Claude and a prompt's source on launch, in the
  Claude queue or in the undelivered list. Preserve the adapter version, setup, session, mode evidence, queue, SDK input
  UUIDs, reply and tool identities across adoption. Check writes before replay (detail). Format 17 adds manual
  compaction (R-650Q4). Format 18 adds steers Codex accepted but hasn't added to the conversation, when the host took
  each prompt, and whether an ACP prompt was sent into an open turn. Format 19 adds Claude adapter version 4 and the
  effort it last reported. Refuse these under earlier headers. Format 20 keeps a running ACP clear apart from the
  conversation it would replace. A clear saved after its switch by an earlier format finishes in the new conversation
  (detail). Format 21 adds the later prompts that share a message with the first, and whether a turn still holds back
  what waits behind a command (R-ACCKR). Refuse both under earlier headers. Write format 22. It adds Claude adapter
  version 5, the prompts Claude was handed during a turn and hasn't read, and those it read into one (R-S4ME6). Refuse
  these under earlier headers. Format 16 adds the ACP choice to load first, the attempted load and bounded error on
  fallback, and the ID of an interrupted preferred load. Refuse these under earlier headers even if false or null. Keep
  all previous readers.
- R-HADPJ: Refuse an unreadable checkpoint (one a newer supervisor wrote, or a malformed, truncated or hostile blob)
  without a panic and leave its host untouched (authoritative Unknown unless Error applies under R-BDDCN); an unreadable
  or unfittable event in a readable checkpoint becomes one notice, never a silent gap. With a tag identifying this
  session, an explicit Delete or an in-place Replace with consent to stop the agent whatever its state can still end the
  host (R-FYA95).
- R-PS4ZX: Checkpoints stay under the 16 MiB slot including the current compaction (shedding oldest transcript past 2
  MiB / 8192 events and fitting tool events before keeping; meta and plan updates are cut live and not kept, and
  optional context gives way first at size limits). The prompt record and undelivered list are bounded separately
  (including older runs' larger backlogs, detail). Unwritten agent messages are bounded too, refusing new input (except
  stops confined to the queue, R-HCKBW) and pausing journal reads until drained (bounds and gaps in detail). Refuse such
  input too until restored permission requests with unusable choices (R-2G0T3) and accepted format 11 switches awaiting
  confirmation (R-AE47K) settle. Reserve 20 messages per Codex step. Split long text appends at the event bound. A
  replacement or withdrawal always fits one event. Bound the Codex decision and worker records independently of the
  transcript. Keep up to 64 surfaced and 64 candidate MCP failures. Count ACP content parts Farhelm can't read or show
  in `omitted_parts`, except parts dropped because the stream can't carry their paths. Omit whole-call totals if any
  diff is unreadable. Bound Claude's unread UUID links by the prompt record and its commands by the adapter frame limit.
  Bound reply, tool and task tracking (limits in detail).

**What the user does reaches the agent once**

- R-650Q4: Prompts, permission answers, question responses, cancels, conversation clears and manual compactions are
  checkpointed with their input position before sending, replaying only what the host never accepted. Handing input over
  and closing the runtime exclude each other (late output and local refusals in detail). A retraction is shown to
  viewers only once an accepted checkpoint holds it. Announce the first checkpoint holding a prompt as waiting or sent
  and the first holding its undelivered entry. Warn on broken-stdin loss (which fails a start whose agent outlives it by
  five seconds) and uncheckpointed loss after reconnect (detail). On a Codex protocol failure withdraw unsafe writes
  still in the runtime's hands. Hold the old root's unsubscribe and the new one's first prompt until capture withdrawal.
  Publish live permission changes only after durable acceptance. Save a distinct SDK UUID with each Claude (Farhelm)
  dispatch.
- R-2G0T3: Pending permission requests survive viewer disconnects and supervisor restarts with their fixed arrival
  action and options independent of trimmed history. On Codex allow only exact pending edits and explicit turn-scoped
  access, including for verified child turns. Decline commands. Withdraw a changed proposal. After lost output use
  bounded root history to repair the transcript and establish delivery, never to restore a decision. Require fresh
  permission evidence before continuing. On ACP cancel oversize or unshowable requests, ones with a blank choice label
  or a missing, empty or duplicate agent answer ID (a saved one is hidden, then cancelled once adoption has caught up),
  and lost-tool-state/gap-invalidated requests, and requests about a call that counts as ended by Farhelm, with a notice
  (an output gap retires pre-gap running calls and engages the persisted lost-tool-state guard until the agent answers
  the then-open turn or a `/clear` switches to a conversation without such a loss of its own (detail); a stdout line
  dropped past 4 MiB, or a damaged protocol message other than stdout's unfinished last line, counts as a gap unless it
  counts as a notification (never a `session/request_permission` or `elicitation/create`, wherever its `id` is, nor a
  complete JSON object that the bytes Farhelm kept show followed by non-whitespace bytes on the same line), and in a
  live conversation (one being opened, resumed or set up, a ready session, or a running conversation clear, but not a
  `session/load` replay), a notification dropped past 4 MiB or damaged, another broken JSON line or a tool message
  without a readable call ID clears kept actions and engages the lost-tool-state guard alongside its warning; evicting a
  running call past 256 there also engages it, keeping the remaining tracked calls' actions intact); a gap steps the
  count request IDs come from; a gap in a ready session retires unanswered mode and setting changes with a warning, as
  does a stop that names them (R-HCKBW), keeping any possible bypass warning without confirming the mode (older
  checkpoints, title mismatch, post-gap read, and ignored `rawInput` and `_meta` in detail). Omit optional times before
  refusing an otherwise admissible request for size. On Claude (Farhelm) require the session folder, origin, exact tool
  and whole input to fit together. Allow only the exact live call once. Withdraw on abort, lost output or exit. Deny
  incomplete or oversized requests and fail on ambiguous SDK request IDs (supported actions and receipts in detail).
  Report tool denials from Claude's result and explain missing safety verdicts.

**The protocol**

- R-A6JEC: Pin Claude (Farhelm) to the approved canonical folder. Require trust before shell startup. Check the folder
  then and again in the wrapper's environment before SDK use. Home and its ancestors are allowed. Check Node, the global
  SDK, executable and resume target through the wrapped adapter without opening a Query. Require one bounded reply after
  shell startup (limits in detail). Load user, project and local settings. Render the Claude Code preset fresh with this
  launch's instructions on start and resume. Check the model and effort before the first prompt. Guarded also requires
  advertised auto support and explicit acceptance (versions and tool exclusions in detail). Check the first root
  initialization against the folder and model, and session and Guarded mode throughout. Latch observed bypass. Log only
  the name of an unknown update and show no notice (R-GB1W8). On disagreement or lost output fail closed, warn and
  return waiting prompts. Interrupt once on a mode conflict. Codex checks the gateway, provider, instructions and
  effective permissions before accepting a root. Resume only the verified target, holding the launch prompt behind any
  automatic goal turn. Model and effort picks apply to the next user turn. Save them only on confirmation (detail). On
  ACP restore launch permissions on clear and apply mode, model and effort before the first turn and, on `/clear`,
  before switching to the new conversation (a model or effort the agent does not offer is a warning: R-ZE9PQ). Save the
  active pair on an accepted `/model` or `/effort`. When plain Restart carries it, its exact IDs replace both launch
  selectors (an absent ID leaves that setting to the agent), and a fallback at Restart or `/clear` updates it only when
  setup finishes normally. Warn when any setting answer, the user's own included, reports another value or omits the
  requested choice, or, for the user's own mode change, does not say which mode is active. A named start or Restart
  continues by resume or load or fails. A Restart with no conversation content to carry tries load first when available,
  unless retrying by resume after an interruption (replay, fallback and warnings in detail). Uncontinuable runs capture
  nothing new and withdraw Restart of that launch. Unusable or >128 B opening IDs, a resume or load answered with
  another conversation, and a protocol version other than 1 fail (superseded changes and answer order in detail).
- R-BED4Q: On a confirmed idle Codex root with live support and no active or unknown goal, use thread/compact/start
  once. An empty reply acknowledges the request. Only the matching compaction item and successful turn can establish
  completion. Withhold estimates on ambiguous evidence (R-GB1W8).
- R-GB1W8: Codex keeps client and server IDs separate and fails on ambiguous messages or unanswered setup requests. Keep
  routine MCP startup quiet. Show failures once per attempt and root warnings safely. For unknown Codex root updates
  give one compatibility notice and log only a safe method identifier (detail). Claude's are only logged (R-A6JEC).
  Except for one recomputed estimate during manual compaction on verified Codex 0.180.0 or later (R-BED4Q, exclusions in
  detail), Codex accepts only a consistent latest-call breakdown for the confirmed root's active turn and known
  effective model, as a display proxy (R-K9N6P, exclusions, resets and recovery in detail). On ACP mark each non-text
  reply or thought part in place. Show one dim notice each for unreadable tool IDs, non-text user messages and other
  unknown updates. Log distinct kinds as safe identifiers within the diagnostic limit (detail). Show banners before the
  initialize reply as startup output and reset the warning count on that reply. Unhandled requests are refused (except
  under a waiting request's ID, R-FW5K0), and non-protocol output is noticed a few times then skipped, though a broken
  JSON line can count as lost output, which is always noticed, or make later permission requests be cancelled (R-2G0T3;
  detail). Consume session info and usage quietly. Keep only valid context for the current ready run, conversation and
  model (validation and resets in detail).
- R-FW5K0: Claude root questions need unique texts and never take generic Allow (supported shapes in detail). Codex root
  forms require explicit submission and can be nonblocking. Refuse secret or ambiguous questions. On a connection that
  was offered ACP forms, hold each form of the open turn for the user and answer its request exactly once, in the
  agent's own names and types. Refuse a malformed one as invalid, cancel one that comes outside the conversation's open
  turn, and decline whole, with a warning, one Farhelm cannot show or check as meant or that plainly asks for a
  credential. On any ACP connection, a request of any kind under the ID of a form or permission request that still waits
  ends the session's protocol with nothing more sent. Logs and warnings never repeat a form or an answer (reply table
  and withdrawals in detail).
- R-3CZP5: Switching to an unrestricted mode latches YOLO for the run (kept across `/clear`, except that an ACP
  candidate dropped before the switch latches nothing); a Guarded launch that cannot be guarded fails before the first
  turn. On ACP a Guarded `/clear` switches only to a conversation confirmed in an asking mode and otherwise keeps the
  old one, except that a clear an earlier supervisor had already switched fails the run (detail). Codex also fails if it
  loses the agreed permissions during a session (including live changes under R-072SE), withholding prompts and grants
  and interrupting the active root turn. A refused candidate leaves the existing root in place. Preserve run-long
  warnings across adoption even after a later restriction. On Claude verify model support and require an accepted switch
  to auto at Guarded launch, resume and after reset. Check the new root's model and initial auto report after reset.
  Hold prompts and approvals until verified. Failure or timeout ends the exchange.
- R-BWGME: Refuse a clear during an unresolved permission switch or manual compaction. When clearing changes
  permissions, require the disclosed launch setting. Keep the old conversation on refusal. Verify required launch setup
  before releasing fresh work, failing visibly on uncertainty. `/clear` opens a fresh conversation (resetting the
  transcript and detaching viewers to attach again) only on a ready run with an idle root and no held prompt, never
  resending the initial prompt. A refusal gives the reason and changes nothing. Background work can continue across the
  switch, with a warning. On ACP prepare the new conversation beside the old one and switch only once it is set up. Drop
  it, and keep the old one, if opening or Guarded fails, if it grows too large (R-PS4ZX), or on lost output, a broken
  stdin or a stop. A refused model or effort is only a warning (this and clears an earlier supervisor had already
  switched in detail). Until the run switches, refuse a viewer's prompt by ID. The app holds messages typed then and
  gives them back if no new conversation opens (R-A70GF). The switch is published only once a reconnect can recover it
  even if the host's journal lost the agent's answer. After that, prompts and Restart never revert to the prior
  conversation, except an ACP Restart that chose its conversation before the switch (R-BPTZ2). Keep the prompt record
  and clear the old conversation's undelivered list (R-ACCKR). The fresh snapshot also reports each input lost during
  recovery (R-650Q4) (in-flight prompts and permission requests in detail). Claude keeps the Query. Withdraw capture
  before sending Clear and honor even unexpected or late resets. Suspend sending and Restart on timeout. Return waiting
  prompts for recall on timeout or reset. Retire old decisions on reset and require fresh confirmation for Restart
  (R-S249S). Withdraw Restart if a ready Claude Query loses output, even on resume.

**Viewers and other agents**

- R-ZE9PQ: Include current compaction support and operation state on attach and live, outside replay. Omit context
  during compaction. Take the snapshot, prompt record and undelivered list under the attachments lock that replaces the
  old viewer. Replace or withdraw an entire reply or thought by ID. Match Claude text by message and block order and
  mark incomplete replies. Withhold raw Claude thinking, signatures and encrypted blocks. Join Claude tool results by
  scope and call ID (detail). Withhold restricted Codex answers, including their questions. Show up to three linked
  workers and an overflow count outside history. Name a Codex worker by its task path without one leading `/root/`,
  keeping nested names (sources and fallbacks in detail). Attach serves one snapshot, the record and list in `Prompts`
  messages, `ReplayComplete`, then live events, only while connected to the host (refused before takeover otherwise,
  with the link's reason, or as not found with the way out once the host is gone, and refused to retry while a cleared
  conversation, a change of root confirmation, a queue removal or prompt return awaits publication). Detach viewers on
  re-adoption, a host refused for good or gone, Restart, transcript replacement or a refusal that won't fit the backlog.
  `PromptsSaved` is live only. Phase, queue, unread prompt, pending-change and turn uncertainty changes are live only.
  The snapshot supplies all five, including lost continuity even without a retained gap. Keep the uncertain turn's start
  for identity and omit elapsed time through its end. Pass over stdout and gaps after the exit, or once the protocol
  stream closed or was given up on with an Error (ordering in detail). In snapshots and live metadata, drop context
  before it costs any other data. Omit it from both and skip usage-only updates unless the full metadata fits a live
  update with the largest pair with the longest source tag (detail). Withhold viewer events and refuse attachment for
  retry until a checkpoint holds a live permission change, Compact admission or a user's cancellation of Compact before
  handoff (R-650Q4).
- R-HCKBW: Hold the attachments lock from ownership check through delivery, and refuse input from an attachment made
  before the runtime last rebuilt its state from a checkpoint or a clear last opened a conversation (a stop aimed at a
  queued prompt from one does nothing, silently). Runtime refusals go to that viewer alone, naming the prompt, the
  question and attempt, compact request ID or the clear when it was one. A refusal that won't fit the backlog detaches
  the viewer to attach again (R-1RGP7). Non-direct input closes the attachment, and a stop acts only on the turn,
  prompt, queued prompt, permission request, compaction or pending change it names, at most once per request. A new
  explicit stop can retry a rejected or timed-out Codex interrupt. Once the open turn is cancelled, give negative
  answers to its pending and later requests and forms. A turn that finishes withdraws those still pending. A question
  takes one response and refuses any other. A root stop leaves child requests alone. While an ACP form waits mode and
  setting changes are refused. One attachment's inputs are handled, and the events they cause reach viewers, in the
  order they arrive (refusals excepted, detail). For Codex, check each file against this session's completed uploads at
  acceptance and again at handoff, even after adoption. Check the model's media support at dispatch. Only a typed
  command from the current viewer can change live permissions.
- R-D4659: (Dormant: R-JWP00) Refuse another agent's prompt before queueing during manual compaction or a live ACP
  permission change. Otherwise delivered prompts go immediately to sessions that split turns unless held (R-S4ME6,
  R-BWGME), else wait in the runtime's prompt queue (R-ACCKR) unless retracted, and refuse past its bounds or while
  waiting, ended, backpressured, or unreadable (detail).
- R-S4ME6: Refuse steering and Queue during manual compaction. Otherwise a steer joins the turn the viewer saw, keeping
  its clock, or comes back without starting a turn. Explicit Queue waits for a new turn. Claude (Farhelm) gets the
  user's other messages during a turn at once, and running commands and subagents go to the background so that it reads
  them within moments. It never loses work to them. If it hasn't read one when the turn ends, that one opens the next
  turn. Adapters before version 5 always wait. Only a matching root result finishes a dispatched prompt. Send one
  interrupt per turn without claiming individual task controls. Keep tracking background work (R-N0Z5E). Keep waiting
  however long pickup takes, and through an outstanding interrupt or reported queued work. Autonomous replies have their
  own clock (detail). Child requests and nonblocking forms hold neither back. For agents that split, a prompt during a
  turn ends the open turn as superseded (with no `finished_at_ms`) in the same step and starts the new one (carrying
  over running tool calls), except while a permission request or a form is pending or after a cancel (detail).
- R-KJKNC: From Claude adapter v2 on use only the live built-in and verify the manual boundary and command result.
  Refuse Compact if the adapter has seen newer root replies than the supervisor. Handle autonomous replies normally
  until the matching handoff, including on adoption. Read a summary on the same Query at startup, after successful root
  results, after a failed or stopped turn that ended on another model than the session opened with, and after manual
  compaction. Show only a current estimate against the effective window. Keep existing v1 sessions running without this
  action.
- R-ACCKR: During manual compaction refuse desktop submissions before queueing. During a live ACP permission change
  refuse new prompts from every sender before queueing, by ID where applicable. Otherwise prompts the agent cannot take
  yet wait in one queue in arrival order (steers go first during their turn, up to 16 prompts and 128 KiB, refusing past
  either and counting each steer from intake until the agent adds it to the conversation). When a turn can start,
  everything waiting goes in one message and one turn, except that Claude's are parted by sender and an ACP command goes
  by itself. Each keeps one ID across queue updates, release and adoption. Every change reaches live viewers as one
  whole-queue update. Record every open prompt and the 64 most recently accepted settled ones by prompt ID in acceptance
  order, tracking which an accepted checkpoint holds. Refuse repeated IDs still in the record or undelivered list and
  new prompts while 64 or more sent prompts lack evidence of a read (evidence and settlement in detail). Claude
  (Farhelm) requires the input UUID on a root reply and echoes the prompt before the turn starts. Preserve who supplied
  a Claude prompt through approval, recovery and recall. Return protocol refusals and expired steers by ID to the
  sending attachment if still present. Keep other prompts the agent did not get or may not have got, with their text and
  file paths, in a separate list across Restart and between directly integrated agents on an in-place Replace (R-BQ832).
  Warn for each prompt, distinguishing possible from certain loss and quoting its escaped start when available. Count
  its files and advise adding only those missing on recall. Give totals for several prompts together (bounds and
  accepted gaps in detail).

## Rules

### R-N0Z5E: Status

A running agent reads Waiting while a permission request, including a linked child's, or a blocking form (R-FW5K0) waits
for the user. Otherwise it reads Running while it starts, has a root turn open, runs a manual compaction or has
confirmed background work, and Idle at rest. A nonblocking form alone changes none of these readings.

Report `has_background_work` independently of Waiting. Count linked children doing work and commands still running after
their turn ends, including work outside the visible rows (R-ZE9PQ). A child waiting on approval or user input doesn't
count, even before its status catches up with its request. A sibling can still be running. Match a command's completion
by thread, turn and item even after a new turn starts. A root turn ending or being interrupted doesn't by itself end a
command.

Accepted gap (temporarily accepted): in Codex (Farhelm) and Claude (Farhelm), when only a linked subagent awaits
permission and no other subagent or outliving command is running, the session reads Waiting with `has_background_work`
false. Even an active (or steered, in Codex) main turn then goes uncounted by Stop, Restart, Suspend and automatic
suspension (R-ZHVGQ, R-SCEC9). Revisit for both agents under `efforts/direct-agent-experience.md`.

For Claude, count active local agents and other background tasks once each, pending work included. Exclude ambient
watchers. A background snapshot replaces only background membership. Absence doesn't establish success. A task can
resume with the same ID. Order run IDs within that task only. Ignore older runs and mark tracking incomplete for an
ambiguous update. Keep paused tasks out of the count until an explicit resume or a new run. A list can still include a
just-paused task.

Report `background_work_unknown` separately when tracking is incomplete, including after a gap, on tracking overflow,
while checking an early activity report or when a linked child's state is unknown. Missing evidence blocks automatic
suspension (R-AM9XZ) but alone never requires consent to Restart (R-BQ832). Report these two flags only for a live
agent. A change in either changes the listing even if the session still reads Waiting.

The runtime's status takes the precedence terminals' does, with R-BDDCN's three direct-agent exceptions, so an ordinary
exit keeps the stop annotation and exit code the session's record holds. Only a runtime connected to its host can say
what the agent is doing: one that is connecting, catching up, reconnecting or closed (without a permanent refusal) reads
provisional Unknown even while it keeps the core it served before, so the session list changes when the connection does.
A runtime started for a launch later than the restored row's (R-HQJ57, R-BQ832, R-WQRM7) reads authoritative Unknown
until it restores its first state or finds the host gone. This drops the backup's status at once. Later disconnects are
provisional. A recorded failure or Interrupted still shows, as does, while the runtime is not closed, an exit that core
witnessed. A closed runtime's own core exit is unattributed per R-1PMHJ, so only a durable exit still shows.

Accepted gap: the supervisor remembers only in memory that a launch after the backup awaits its first state. A second
cold supervisor restart before that report returns the session to provisional Unknown until the host reports or is
confirmed gone, as for refused hosts on restart (R-A2A3P). Restoring an older supervisor database is unsupported
manipulation of Farhelm-owned state and does not warrant a schema migration.

A durable exit alone does not show while a runtime that is not closed cannot say that the agent ended, as after a
supervisor restart: nobody has read that process, and an earlier refusal of it is not remembered. The session reads
provisional Unknown and still carries the recorded stop annotation, so the session list keeps the status it last had,
normally that exit as it was worded (R-PR742, R-ZKTPS); a list that had not yet seen the exit goes on showing the older
status until the process is read or found gone. What reads the live listing counts the session as not ended: Uninstall
refuses (R-K8PV2) and idle suspension waits (R-AM9XZ). A recorded Interrupted still shows, since it is recorded for a
restart of the computer, which ended the process. So does a durable exit from before such a restart.

Once a runtime refuses its host for good, including after it is later closed, it reads authoritative Unknown even over a
previous cached reading, a witnessed exit, or a durably recorded non-Error outcome (Exited or Interrupted; R-BDDCN,
R-PR742). Only Error still shows: from the durable record, a runtime failure report not yielded to a user Stop, or a
cached launch error, with `agent_ended` false per R-CF6Z6. A runtime reopened on that host after a failed Delete keeps
the refusal until it adopts the host or finds it gone.

Error is the product's Error for a directly integrated agent (R-NDD3T, R-158VX): the run could not open its protocol
session (a failed start, including a startup message lost to a stdin the agent closed while staying alive, R-650Q4) or
lost it (stdout closing with no exit, R-8SQ2T, a request ID used for two waiting requests, R-FW5K0, or losing
confirmation of the root's permissions, R-3CZP5). Its failure report ranks above the agent's exit (R-BDDCN), so the
session keeps showing Error, with the message naming the cause, after the process ends. A user's Stop while the session
was still starting, before any failure, is not a failure, even when stopping the agent breaks its stdin before it is
reaped within R-650Q4's five seconds: the session is Exited with the stop's annotation (R-158VX, R-BDDCN). A run that
had already failed keeps its Error after a Stop.

The Error's `agent_ended` says whether the runtime knows the agent's process has ended: set when nothing serves the host
any more (`Link::Gone`) or an open runtime witnessed the exit on a host it has not refused for good, and clear while the
agent runs, while the runtime cannot tell (a host it has not read yet or cannot reach, unless it found the host gone),
once the runtime is closed (`Link::Closed`), and once the runtime refused the host for good, even after an exit it
witnessed, since a closed or refused runtime cannot speak for the host (R-1PMHJ). It is what lets the app and the helm
treat a stopped failed agent as ended while the session keeps showing its Error.

A late reply cannot revive a failed start. Send no further input except ACP permission cancellations, form cancellations
(R-FW5K0), unsupported-request protocol errors (R-GB1W8), refusals of Codex and Claude requests, targeted containment
interrupts and the interrupt on a Claude mode conflict (R-A6JEC, R-3CZP5, R-650Q4).

A conversation clear (R-BWGME) is no startup. The clear itself leaves the root idle. Background work still counts. The
agent's stderr meanwhile is not shown as checkout notices (R-8SQ2T). An ACP clear whose new conversation cannot be
guarded leaves the run as it was (R-BWGME). Only one that an earlier supervisor saved after its switch fails the run
(R-AE47K): the session is Error, as for a failed start, but its session had opened, so the agent ending or a Stop
afterwards does not read it as one that never opened. An agent that ends while a clear runs is an ordinary exit.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::unconfirmed_stop_rechecks_direct_compaction,
test:claude/mod.rs::callback_collision_survives_exit,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_later_direct_host_needs_only_one_probe_before_its_first_status,
test:codex/children.rs::a_command_outlives_its_turn_and_the_root_switch,
test:codex/children.rs::tracking_limits_preserve_confirmed_work, test:claude/tasks.rs::background_is_a_level,
test:claude/mod.rs::task_activity_across_adoption, test:claude/mod.rs::waiting_child_preserves_sibling_activity,
test:claude/tasks.rs::registered_after_orphan, test:claude/tasks.rs::pause_before_removal,
test:claude/tasks.rs::pending_background_work,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::background_changes_refresh_a_waiting_session,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::status_follows_the_session_state,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_waiting_form_reads_as_waiting_until_it_is_settled,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_core_reads_unknown_unless_its_host_is_connected,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::closing_a_runtime_that_refused_its_host_never_reports_its_agent_ended,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_delete_keeps_a_refused_host_s_session_unknown,
test:crates/farhelm-supervisor/src/service/core/direct_agents.rs::losing_the_host_alone_changes_the_listing,
test:crates/farhelm-supervisor/src/service/core/direct_agents.rs::a_permanent_refusal_alone_changes_the_listing,
test:crates/farhelm-supervisor/src/service/status.rs::a_host_refused_for_good_lists_as_an_authoritative_unknown,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_host_s_guarded_delete_names_the_delete_that_works,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_agent_ending_while_clearing_is_an_ordinary_exit,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_failed_run_ignores_a_late_answer_to_its_startup_requests,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_unreadable_conversation_id_fails_the_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed,
test:crates/farhelm-supervisor/src/service/status.rs::a_direct_agents_failure_report_ranks_below_a_launch_error_and_above_an_exit,
test:crates/farhelm-supervisor/src/service/status.rs::a_stop_during_a_direct_agents_startup_is_exited_not_its_early_end_error,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_restarts_error_outlives_its_agents_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_early_end_is_flagged_whatever_stderr_it_quotes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_start_whose_input_breaks_fails_unless_the_agent_ends,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::stop_records_an_exited_direct_agents_exit_code,
test:crates/farhelm-supervisor/src/service/status.rs::a_recorded_exit_waits_for_an_open_runtime_to_read_its_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_exited_session_in_front_of_a_hung_host_is_not_called_ended

### R-KS6WW: `terminal_missing`

A host that answers but cannot be read may recover, so it keeps the flag clear (R-NMG3V). An exited agent's host still
holds its transcript, which stays viewable (R-0HQSX).

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed,
review

### R-8SQ2T: A dead protocol stream

The Error quotes an excerpt of stderr: its last few nonblank lines, at most 500 bytes, as for a terminal agent that
never started (R-XSS0B). A process closes its stdout as it ends, before its host has reaped it, so the stream closing is
an error only when no exit follows within five seconds; an exit within them (a Stop's signal, say) is an ordinary exit.
A run that already failed (a start that failed, a Restart that could not continue its conversation) keeps its own Error
when its stdout then closes, since that error names the way out. Stdout after the exit is passed over (R-ZE9PQ), so its
closing then is no error either. The excerpt of an agent that became ready holds only what it wrote since then, because
startup output is hidden from that point (R-20EX4). A ready agent that crashes keeps the status Exited (R-N0Z5E), and
the notice gives the reason beside it. The notice has the excerpt's bounds. A run that already has an Error gets no
second notice. An exit the user caused gets none either, including when a failed Restart or Delete reopens the session
or a restarted supervisor finds the exit of a recorded Stop. Accepted gaps: stderr that arrives after the exit is not
added, a ready run adopted from an earlier build's checkpoint can still quote startup lines, and a run adopted while
starting from an earlier build that had stopped showing its output at 40 lines never shows the lines hidden before then,
though its Error still quotes the last ones. Another accepted gap: a supervisor that dies during a Restart or Delete,
after ending the agent but before saving that, leaves the next one unable to tell, so the notice can appear.

While the protocol is starting, nonblank stderr lines also show as checkout-preparation notices, so a login shell's or
managed checkout's output is visible as it happens (R-20EX4). They share the transcript's own 2 MiB and 8192-event ring
(R-PS4ZX), dropping the oldest events first and marking the drop when full rather than stopping at a separate startup
line cap.

Codes and overwritten text are removed before a line is shown, cut or kept, so a line with nothing else counts as blank.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stderr_cleans_progress_before_marking_a_cut,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_ready_crash_quotes_only_post_handshake_output,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_ready_stream_reports_its_tail_only_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_a_committed_stop_suppresses_the_crash_notice,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_recorded_direct_launch_error_remains_deletable_after_its_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::adopted_stops_do_not_look_like_crashes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_protocol_stream_is_an_error_with_an_excerpt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::status_follows_the_session_state,
test:crates/farhelm/tests/e2e/direct_agents.rs::stop_leaves_the_final_transcript_viewable,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::stderr_is_shown_while_starting_and_excerpted_on_failure,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::startup_output_continues_past_forty_lines,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::startup_notices_trim_oldest_first,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_starts_error_outlives_its_closed_output,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_stderr_line_past_the_line_bound_is_kept_as_its_marked_beginning

### R-AE47K: Checkpoints are read for good

Format 16 keeps the ACP opening choice even before initialization, the ID of an interrupted preferred load separately
from outstanding calls, and whether a resume follows a rejected load, with the first error (R-A6JEC). Bound that error
on restore as on save, just as for a load after a failed resume. Check raw field presence in both named and positional
encodings. Refuse these additions under earlier headers, even if false or null, and in other drivers. Earlier
checkpoints keep the preference for resume. Adoption continues the saved exchange without repeating a call the host
already accepted (R-650Q4).

Format 15 adds `claude` and the prompt source. Refuse source fields on launch, queued and undelivered prompts under
every earlier header, even when false. Only a Claude launch with an initial prompt may mark it as agent-supplied. ACP
and Codex queues never carry a source field. Keep the running adapter's version, launch paths, session UUID and
confirmation, setup phase and deadline, requested permissions and evidence of auto or bypass, turn and result counters,
outstanding interrupt and prompt queue. Never reopen the Query on adoption. Keep the SDK input UUID in
`client_user_message_id` on each Claude prompt. Check each saved command against the adapter version, operation, launch
and any associated UUID before replay. Preserve its original bytes and input position. Keep the host write confirmation
for a dispatched turn. Reject a pending root approval or form without its open call and eligible turn (R-2G0T3,
R-FW5K0). A saved form must link to an AskUserQuestion call. Check its structure without reapplying the current
credential heuristic or requiring the current wording of the message.

Format 14 records the last request identity and run-long permission warnings separately from the viewer binding. Earlier
formats cannot supply this history. Never reconstruct live authorization from storage alone.

A running agent host outlives releases and holds only its latest checkpoint, so whichever supervisor adopts it next must
read what an older one wrote. A checkpoint starts with a magic and a format number; a format's frozen fields are never
renamed, retyped or removed, and a change that cannot keep that is a new format number with the old one still read. The
golden blobs are adopted by a real runtime against a real host, not only decoded, and are never regenerated: a new
format adds its own beside them.

This build writes format 22. It admits Claude adapter version 5. In order, it keeps every prompt that Claude was handed
for a turn and hasn't read, with its text, files, client ID and whether its turn ended without it, and the IDs of those
it read into the open turn. Refuse these under an older header, in an older adapter and in other drivers. A prompt can't
be unread and read at once, name an ID twice, or push the queue past its bounds.

Format 21 lists beside each prompt in the write-ahead record the later prompts that went in the same message, and the
same for the submission or turn they opened (R-ACCKR). Refuse the lists under an older header, on anything but a prompt,
when empty, with a repeated ID, or with more than the queue holds. Under an older header each message carries one
prompt. An ACP turn also keeps whether the prompts behind it wait for its end, because it or the next of them is a
command. Adopting it must not cut that turn short. Refuse this under an older header too, where no turn holds prompts
back.

Format 20 keeps a running ACP clear apart from the conversation it would replace (R-BWGME): the clear's ID, and once the
agent named it, the candidate's ID, settings, the newest update beside them, remaining steps, commands, warnings, in a
Guarded run the last confirmed mode, whether it is in doubt and whether the repeated request is out (R-3CZP5), reports
of unrestricted modes and the cause of any loss that could concern it (R-2G0T3). Read the candidate's settings, commands
and kept update as tolerantly as the run's own (R-FTVTY). If its settings or kept update can't be read, drop the clear
once the journal is replayed. Never treat such a candidate as confirmed. Refuse the field under an older header, even
null, and in other drivers. Refuse the loss cause for tool activity during a clear's setup under an older header too.
Adopt an older checkpoint whose clear still waits for `session/new` as such a clear. Under format 20 an ACP run in
`Clearing` without the field is a clear saved after its switch (next paragraph), so refuse it with `session/new`
outstanding.

**A clear saved after its switch.** Before format 20 an ACP run left the old conversation as soon as the agent named the
new one, so such a clear cannot return. Its remaining setup runs in the new conversation, against the settings the run
last had reported. In a Guarded run the run fails and sends no held prompt if Guarded cannot be confirmed as at launch
(R-3CZP5), or if lost output or a broken stdin interrupts the setup. A stop does nothing, and the user is told to use
Restart if the setup doesn't finish, or Stop where Restart isn't offered (R-3XDE5), after taking back any waiting
message. In any other run lost output, a broken stdin or a stop ends the setup in the new conversation, with a warning
that the model or effort may not be the old ones. Lost output ends it whether or not the agent had been handed the step
it waited for. Any loss during this setup keeps the lost-tool-state guard on until the agent answers a turn there.

Format 19 admits Claude adapter version 4 and the effort that adapter last reported (R-A6JEC). Refuse that version under
earlier headers, and a saved effort from an older adapter. Format 18 keeps each steer that Codex accepted but hasn't
added to the conversation, with its text, files, recordings, client ID and target turn, when the host took each prompt
in the record, and whether each unread ACP prompt was sent into an open turn. Refuse these fields under earlier headers.
Read and ignore the pickup deadline that formats 15 through 17 saved for Claude. A prompt from an older checkpoint has
no time unless its turn has one. A steer an older supervisor recorded as read stays read.

Only formats 17 and later admit manual compaction state, a compaction write and estimate sources. Reject a compaction
write under earlier headers. Never restore an operation or estimate from a format or driver that cannot support it.
Discard unsupported optional metadata. An older checkpoint alone cannot establish live support.

The launch kind selects the driver. Its protocol must match the checkpoint's, and only formats 11 and later can name
`codex`. Keep the run tag, request counter and outstanding calls with their absolute deadlines, provider ID, root and
confirmation state, active turn ID, initial prompt ID, failure and warning state and YOLO latch across adoption. Refuse
inconsistent setup phases and repeated outstanding request IDs. Continue from the saved step, even partway through an
opening reply. Never initialize an established connection again.

**Reply and thought identity (R-5B6V2).** Preserve the supervisor's item IDs and revisions in the transcript. Only when
all three fields (`item_id`, `revision`, `replace`) are absent, read a reply or thought as an old append. Treat a
partial identity as a damaged event (R-HADPJ). Give old appends stable identities before fitting them to the event
bound. Number from the run tag (zero for formats 1 and 2) and the saved event's position. Reserve disjoint ranges for
the transcript and the history set aside during load, each as large as the transcript's event limit.

ACP supplies no item ID. Start a new item with the journal line's end offset beyond those reserved ranges. Continue the
last retained item instead when it is text of the same kind (reply or thought), even across adoption. Continue from the
last revision after splitting a long append (R-PS4ZX). Use the same adjacency rule for old text.

For Claude, keep the run's reply number and revision counters across retries and adoption. Save the current stream's
text block indexes and their item numbers, including stopped blocks awaiting completion. Refuse aliased item numbers.
Keep the tool counter and each open root call's number, SDK ID and tool name. Save the assistant message UUID once the
call starts. An ID reserved before the start has none (R-5B6V2). Reject duplicate call IDs and numbers. Several calls
can belong to one assistant message. Preserve task keys and the latest observed run per tracked task across adoption.
Preserve the receipt's task ID or conflict, the original run ID across resumes and each matching notification's call
number, outcome and observation time. Reject duplicate task IDs and keys.

Codex identifies an item within a turn. Keep the mapping from turn and item to the supervisor's number, its kind,
revision, open or closed state, observed start and any summary indices and preview still needed (R-PS4ZX). Keep the next
number across adoption and conversation changes. Refuse a checkpoint that aliases two tracked items. For replies, derive
the viewer ID from the run, conversation and the key for the turn and item. Keep one increasing revision counter for all
replies in that conversation. A later withdrawal must still reach the same row even when the driver has evicted the
item. After a gap, skip a range of revisions for surviving plans and thoughts as well as answers. A viewer may have seen
updates the supervisor missed.

Format 13 adds optional Codex context for the current run, conversation and model. Refuse the field under earlier
headers even if null. Discard an unusable reading without losing the session. Restore it only for the same confirmed
root and unambiguous effective model outside gap recovery. Apply the retained journal tail in order before showing the
reading (R-GB1W8). Format 13 also remembers when missing output or a goal already running at resume could hide a
turn-only reroute. Refuse this flag under earlier headers even if false or null. Thread defaults alone cannot restore
the reading for such a turn. Wait for a fresh reroute identifying its model or a new turn with known settings.

Format 12 keeps the Codex switch check (R-A6JEC), including its root, local start, verified prior pair if known, retry
state, pending call, absolute read and queue deadlines and any unverified attempt. Refuse format 12 fields and call
variants under earlier headers. Check raw JSON field presence even for null, false, zero or empty values (R-HADPJ).
Require exactly one matching pending request ID for a read in flight. A check waiting for completion to retry must have
its original turn still open and no read outstanding. Replay the journal before firing timers. Never renew a deadline,
repeat the start or issue another check for a read in flight.

Format 12 also keeps the MCP startup failures already shown for the current root and those buffered for candidates while
opening a thread (R-GB1W8). Preserve eviction order and check both sets' bounds on adoption (R-PS4ZX). Reject either
field under any earlier header, even if empty or null.

Format 11 has no switch read. If the start was already accepted, let a settings report in replay settle the switch.
Otherwise settle it as unverified at the first admitted step after replay and release eligible prompts (R-ACCKR). A
start still awaiting acceptance follows the ordinary acceptance rules. If the session had already ended or failed,
withdraw its picks on restore instead (R-A6JEC).

Format 11 adds the optional Guarded reviewer to the launch plan (only automatic review on Guarded Codex), and a distinct
`client_user_message_id` to every Codex prompt in the write-ahead record (also Claude prompts from format 15, R-650Q4).
Reject either field under an older header even when null. Save explicit queue intent and a held steer's target turn. An
ACP queue holds neither field. Read the old ACP `mid_turn_prompts` flag as `Split` when true and `Wait` when false or
absent. Never change that choice on adoption.

Keep the Codex turn number and every prompt ID it takes, including steers, even after their rows or record entries fall
out. Save the outstanding submission with its text, files, client ID, target and any deferred stop or completion
(R-S4ME6). Restore model discovery, active and pending settings, a switch awaiting confirmation, a turn's reroute and
the settled pair with its position (R-A6JEC). A refusal returned to the sender stays in the prompt record as `Refused`
(R-ACCKR). No viewer's return channel survives adoption.

For Codex, keep each open server request's typed ID, local handle, owning thread, turn and item, arrival time and exact
action or form, including how to map the answer back. Keep the next handle and complete live edit proposals apart from
the transcript. Preserve child links, activity clocks, outstanding metadata reads, commands and gaps in coverage
(R-ZE9PQ). Refuse duplicate pending IDs, requests without their live turn or records outside R-PS4ZX's bounds. Adoption
continues the same run. Restart opens a different one (R-BQ832).

Save the turn a goal started while the resume reply was outstanding. Tie a pending clear to the ID of its config read
through the candidate's opening reply (R-BWGME). A clear and a recovery scan cannot overlap. Keep the last completed
root turn, the uncertainty of an open turn and the scan's boundary, deadline, budgets, live item keys and permission
check. Require exactly one outstanding recovery read with that deadline until the scan completes. A scan waiting only
for fresh permissions has no outstanding read and keeps its original deadline across adoption. Keep raw pages out of
checkpoints and diagnostics. On adoption take the pending reply against the same budget and restart only the reads
(R-2G0T3).

Format 10 adds the prompt record and undelivered list, the number of conversations opened by `/clear` in this run, the
prompt ID on each unwritten prompt and on the turn it started, and the driver's evidence about outstanding prompt
requests, including those whose turns have split (R-ACCKR). These are frozen fields (R-FTVTY). Refuse them under an
older header, even empty or null. Refuse a record or list past its bounds (R-PS4ZX) or with a repeated ID (R-HADPJ). A
transcript row remains an ordinary stream event.

Adopting formats 1–9 starts with an empty list and a conversation count of zero. Count prompts already written as read.
Keep outstanding prompts, deriving the record's ID from the run and any missing prompt IDs from the run and their
places, the same on every adoption. A waiting prompt saved without an ID can be part of a queue already at 128 KiB. Keep
its derived ID in the record, paired in queue order, so its entry in the queue takes no more room even at the next
checkpoint. The ID stays with that prompt as others leave.

Format 9 is still read and adopted. It has format 8's fields. The number tells its requests apart from those of earlier
builds. Format 8 is still read and adopted. It adds what the driver keeps about the questions an agent asks the user
(`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-MG4R6): in `AcpState`, whether this connection offered the agent
forms (`forms_offered`), the count its question IDs are minted from (`next_question`, never restarted within a run) and
the questions still waiting (`questions`), each with the agent's own request ID, property names and option values beside
what viewers see; and in the record of unwritten messages, the user's response to one
(`OutboundKind::QuestionResponse`). The waiting questions are a frozen type of the driver's own (R-FTVTY). A resolved
question in the transcript or `set_aside` is an ordinary event. Check the three fields' presence in raw JSON and refuse
each under formats 1–7, even when null, false, zero or empty, and refuse that message kind there too (R-HADPJ). Adopting
formats 1–7 starts with no forms offered and no question waiting: such a connection was never told that it may ask, and
an adoption never tells it. From format 8 on, the waiting questions are held to the stream's bounds and to the rest of
the state. A question on a connection never offered forms, outside the ready session's open turn or after that turn's
cancel, with an ID this run did not mint for it, or sharing the agent's request ID with another question or a permission
request makes the checkpoint unreadable (R-HADPJ).

Format 7 is still read and adopted. It adds two optional things to format 6's frozen state: `tool_state_lost` on
`AcpState` (R-2G0T3), and the waiting prompt's ID below. Check field presence in raw JSON and refuse `tool_state_lost`
under formats 1–6 even when null (R-HADPJ). Adopting formats 1–6 starts with `tool_state_lost` absent, unless one of
these holds: the open turn is marked uncertain; the current run's part of the transcript (after the last Restart
separator) holds an output gap or an `OutputLost` warning (or a plain warning with the same text, which builds before
format 5 wrote and later ones keep); or earlier events were dropped and no Restart separator is left, so that part may
be incomplete. Each engages the lost-tool-state guard, retires the running calls and withholds approval of the requests
waiting there, as an output gap does (R-2G0T3). The adoption itself marks no turn uncertain and retires no setting
change. Accepted gap: a message these formats ignored, or a running call they stopped tracking, without such a row is
not detected.

Builds that wrote formats 3–8 could misread, shorten or lose what a request or tool call message said, and the state
cannot tell. Adopting one drops the details of every waiting permission request, which can then only be refused, with a
warning (R-2G0T3), except that a saved request from any format whose options fail R-2G0T3's choice check is hidden and
cancelled instead, leaving the rest of the conversation open. It also drops the kept action of every running call.
Unless a loss retired it, the call keeps running under its ID, and a request about it is cancelled until the agent gives
the call's whole action again (R-2G0T3).

Format 7 also keeps the ID the app gave a waiting prompt (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-QEZRK),
optional, as a frozen field of `AcpState.queued`'s entries. Under formats before 7 refuse even a null one on a waiting
prompt (R-HADPJ), and derive the missing IDs as above. From format 7 on, a waiting prompt's ID that isn't a valid stream
ID makes the checkpoint unreadable (R-HADPJ). In the transcript and `set_aside` it is an ordinary part of the event, so
an event with such an ID counts as one that can't be read (R-HADPJ).

Format 6 is still read and adopted. Its only addition to format 5's frozen state is the optional recording list
(R-Q6JN1) on each waiting prompt in `AcpState.queued`, in a frozen type of the driver's own (R-FTVTY). Under formats 1–5
refuse even an empty or null list on a waiting prompt (R-HADPJ), and restore waiting prompts without recordings. The
transcript's `UserPrompt` events and those in `set_aside` carry the list as a tolerant part. Drop it there when reading
formats 1–5, and in any format when it can't be read or doesn't fit its prompt, and keep the prompt. On a waiting prompt
from format 6 on, such a list makes the checkpoint unreadable (R-HADPJ).

Format 5 is still read and adopted. Its only addition to format 4's frozen state is optional `requested_at_ms` on each
`PermissionWait` in `AcpState.permissions`. Under formats 1–4 refuse even a null field of that name in a wait (R-HADPJ)
and restore waits with unknown start times. In both the transcript and the copy set aside during a load (`set_aside`),
clear `TurnFinished.finished_at_ms` to `None` when reading formats 1–4. Earlier writers could date old output at
reconnect. From format 5 on, keep the observations in the embedded events (R-FTVTY). Tool starts live only there. An
orderly stop saves again only for outstanding input or changes to the undelivered list (R-4TAK1), so observations since
the last checkpoint can disappear on adoption. Never date them again from the replay.

Format 4 is still read and adopted. It extends format 3 with `LaunchPlan`'s flag distinguishing exact model and effort
IDs from launch selectors, `AcpState`'s saved pair and pending fallback, and the category of a pending explicit switch
(R-A6JEC). Adoption of formats 1–3 starts with ordinary selectors and no saved pair. Accepted gap: a switch already made
in such a run is indistinguishable from the opening defaults, so only a new switch can save a pair for Restart.

Check field presence in the raw JSON. Refuse format 4's fields in either `plan` or `driver` under a format 1–3 header,
even when false or null. From format 3 on, refuse `open_tools` from formats 1 and 2. Override IDs in either object must
fit the stream's ID bound. Format 4's optional `accepted_at` on the driver requires a saved pair and cannot exceed the
checkpoint's output offset. Its absence means zero. Violations make the checkpoint unreadable (R-HADPJ).

Format 3 is still read and adopted. It gives tool calls stream IDs of their own (R-5B6V2). The driver's state saves the
run's tag, its call counter and the calls it still matches the agent's messages to, where formats 1 and 2 saved the IDs
of the calls left running. Format 3 also keeps each pending permission request's whole action and each running call's
last reported one, whose title is the call's own as R-2G0T3 defines it, each read as unknown when absent, and whether a
running call keeps no action because a report about it held something Farhelm cannot read or show, read as not when
absent. Formats 1 and 2 are still read and adopted, and each call they left running keeps its ID, which also serves as
the agent ID its later messages are matched by; a request they held, having no action, is offered and answered only as a
refusal, with a warning saying why (unless its options fail the choice check, R-2G0T3), and a call they left running
keeps no action, so a request about it is cancelled until the agent's own update gives the call's whole action again
(R-2G0T3). A blob whose driver state does not fit its header's format, format 3's fields under an older header or an
older format's under format 3's, is refused as unreadable (R-HADPJ), since no writer produced one.

Format 2's body is format 1's, field for field; it is a new number because the driver's state and the record's message
kinds can hold values format 1's readers refuse, those of a conversation clear in progress (R-BWGME). A blob under
format 1's header that holds such a value is refused as unreadable (R-HADPJ), since no format-1 writer produced one.

Accepted gaps: a tool call left running in a checkpoint an earlier supervisor wrote, whose agent-supplied ID has exactly
the shape of a replaced identifier (`id-` and 24 lowercase hex digits), loses the link to the agent's later messages
about it once a supervisor that keeps passed-through and replaced tool call IDs apart adopts the host. The driver does
not match those messages to the call, so no viewer shows its later updates, a permission request about it is cancelled,
as one about any call whose action was not kept is (R-2G0T3), also after its turn ended, as R-2G0T3 says of a call that
Farhelm ended (an end the agent reports does not reach it, so only a new start lifts that), and the call is reported
cancelled when its turn ends. If a new call reuses that ID and finishes in the same turn, the older call still causes
requests under that ID without another start to be cancelled until the turn ends. Every other call an older checkpoint
left running keeps its ID and the agent's later messages about it. And a call that had already ended when a format 1 or
2 checkpoint was written is not remembered once it is adopted, so the agent's later messages about it, which before
reached its drawer, show nowhere.

enforced_by: test:checkpoint/tests.rs::waiting_prompt_fields_require_format_eighteen,
test:checkpoint/tests.rs::a_format_17_split_still_says_it_is_unconfirmed,
test:claude/turns.rs::an_old_pickup_deadline_is_read_and_dropped,
test:codex/recovery.rs::adoption_keeps_the_budget_and_discards_uncommitted_history,
test:runtime/tests.rs::claude_adopts_the_second_turn_without_repeating_input,
test:codex/requests/tests.rs::a_restricted_grant_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unusable_saved_request_is_cancelled_before_the_first_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::legacy_queue_at_its_byte_limit_keeps_its_derived_ids,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::old_repeated_ids_keep_distinct_places_in_the_queue,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::legacy_prompts_survive_a_second_adoption_above_the_read_limit,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::only_format_ten_can_hold_the_prompt_record,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_legacy_split_cannot_prove_a_read_from_text,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_one_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_two_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_clear_in_flight_restores_to_the_same_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_two_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_three_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_driver_state_must_fit_its_headers_format,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_running_call_in_an_older_checkpoint_keeps_its_stream_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_running_call_adopted_from_format_two_keeps_its_stream_id,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_three_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_four_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_four_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_five_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_five_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_six_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_six_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_seven_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_seven_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_eight_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_eight_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_nine_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_nine_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_ten_blobs_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_ten_golden_checkpoints_are_adopted,
test:checkpoint/tests.rs::legacy_text_continues_across_adoption,
test:codex/projection/tests.rs::interleaved_replies_keep_identity_and_only_new_text_changes_age,
test:acp/tests.rs::a_session_restored_from_before_the_flag_keeps_queueing,
test:codex/tests.rs::stop_by_steer_waits_for_its_answer,
test:codex/tests.rs::ctrl_c_stops_the_turn_before_the_steer_answer,
test:codex/tests.rs::a_failed_interrupt_allows_one_explicit_retry,
test:codex/tests.rs::a_late_interrupt_error_cannot_rearm_a_new_turn,
test:checkpoint/tests.rs::format_eleven_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_twelve_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_thirteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_fourteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::permission_history_requires_format_fourteen,
test:runtime/tests.rs::format_fourteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_fourteen_codex_golden_checkpoints_are_adopted,
test:checkpoint/tests.rs::format_fifteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_sixteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_seventeen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_eighteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_nineteen_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_twenty_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_twenty_one_blobs_match_the_golden_fixtures,
test:checkpoint/tests.rs::format_22_writes_and_adopts_its_goldens,
test:claude/queue/tests.rs::an_inconsistent_unread_message_is_refused,
test:checkpoint/tests.rs::shared_messages_require_format_21,
test:checkpoint/tests.rs::a_held_command_requires_format_21,
test:checkpoint/tests.rs::older_clears_finish_on_their_own_side_of_the_switch,
test:checkpoint/tests.rs::interrupted_legacy_setup_stays_in_the_new_conversation,
test:checkpoint/tests.rs::clear_state_requires_format_twenty_and_acp,
test:checkpoint/tests.rs::a_clear_must_match_its_outstanding_request,
test:checkpoint/tests.rs::a_candidates_stream_fields_survive_an_upgrade,
test:checkpoint/tests.rs::unreadable_settings_never_confirm_a_clear,
test:checkpoint/tests.rs::compact_intents_require_format_seventeen_and_a_supporting_driver,
test:checkpoint/tests.rs::restart_history_fields_require_format_16,
test:runtime/tests.rs::format_sixteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_seventeen_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_eighteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_nineteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_twenty_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_twenty_two_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_sixteen_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_seventeen_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_eighteen_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_nineteen_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_twenty_claude_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_sixteen_codex_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_seventeen_codex_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_eighteen_codex_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_nineteen_codex_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_twenty_codex_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_fifteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_fifteen_claude_golden_checkpoints_are_adopted,
test:runtime/tests.rs::format_fifteen_claude_active_turn_is_adopted,
test:runtime/tests/codex.rs::format_fifteen_codex_golden_checkpoints_are_adopted,
test:claude/mod.rs::adoption_preserves_the_assigned_open, test:claude/mod.rs::adoption_preserves_the_assigned_prompt,
test:claude/mod.rs::failure_with_an_outstanding_write_survives_adoption,
test:claude/mod.rs::inconsistent_claude_checkpoint_is_refused, test:claude/tools.rs::early_request_keeps_the_call_id,
test:claude/mod.rs::adoption_checks_allow_writes, test:claude/mod.rs::adoption_checks_root_approval,
test:claude/mod.rs::adoption_checks_question_writes, test:claude/mod.rs::adoption_preserves_claude_question,
test:claude/tasks.rs::resumed_child_rejects_late_completion,
test:checkpoint/tests.rs::codex_context_requires_format_thirteen,
test:runtime/tests/codex.rs::codex_context_follows_the_retained_tail,
test:runtime/tests.rs::format_thirteen_acp_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_thirteen_codex_golden_checkpoints_are_adopted,
test:checkpoint/tests.rs::switch_checks_require_format_twelve,
test:checkpoint/tests.rs::mcp_failures_require_format_twelve,
test:runtime/tests/codex.rs::mcp_failures_survive_adoption_during_clear,
test:runtime/tests.rs::format_twelve_acp_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_twelve_adopts_a_switch_read,
test:runtime/tests/codex.rs::an_adopted_switch_waits_for_replay_before_expiring,
test:runtime/tests/codex.rs::a_legacy_switch_waits_for_replay_and_room,
test:checkpoint/tests.rs::older_headers_refuse_codex_state,
test:checkpoint/tests.rs::adoption_refuses_an_unsupported_reviewer,
test:checkpoint/tests.rs::queued_prompt_keeps_its_intent_and_target,
test:checkpoint/tests.rs::a_codex_checkpoint_requires_the_matching_driver,
test:runtime/tests.rs::format_eleven_acp_golden_checkpoints_are_adopted,
test:runtime/tests/codex.rs::format_eleven_codex_adopts_an_unfinished_opening,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::questions_require_format_eight,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_hostile_waiting_question_is_refused,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::waiting_questions_survive_a_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_lost_tool_state_record_requires_format_seven,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_waiting_prompts_id_requires_format_seven,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::launch_prompt_source_requires_format_fifteen,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_queued_prompts_id_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_damaged_prompt_id_costs_one_event_or_the_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_uncertain_turn_counts_as_lost_output,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_certain_turn_keeps_its_calls_without_their_saved_actions,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_run_that_may_have_lost_output_withholds_approval,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_loss_that_is_not_this_older_runs_ends_no_tool_call,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::waiting_recordings_require_format_six_and_valid_metadata,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::transcript_recordings_require_format_six_and_valid_metadata,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::permission_times_require_format_five,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_failed_load_restores_only_known_finish_times,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::override_fields_require_format_four,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_choice_position_requires_format_four_and_a_saved_pair,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::override_ids_must_fit_the_stream,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_late_update_reaches_a_call_that_already_ended,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_an_adopted_call_under_a_digest_shaped_id_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_adopted_call_never_borrows_the_action_of_a_call_sharing_its_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::restored_calls_sharing_an_id_keep_separate_actions_within_the_budget,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_adopted_without_its_action_offers_only_a_refusal,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_about_a_call_running_across_adoption_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_large_tool_events_are_kept_fitted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_adopted_without_its_action_says_why_once,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::format_one_refuses_a_clears_driver_state_without_its_message

### R-HADPJ: An unreadable checkpoint is left alone

A newer supervisor may have written it, and the agent may still be working. The runtime reports authoritative Unknown
unless an Error outcome applies (R-N0Z5E, R-BDDCN), sends the host no input, writes no checkpoint over it and never
shuts it down. Once the host's tag reads as this session's, an explicit Delete or an in-place Replace with consent to
stop the agent whatever its state can still end it (R-FYA95, R-KMFRF, R-JGQCF). Restored blobs are untrusted (R-N3SAM,
R-VTYRT, R-4QTDA): a malformed, truncated or hostile blob is refused without a panic, and an event inside it that this
build cannot read, or cannot fit to the event bound (R-PS4ZX), becomes one notice while the rest are kept, never a
silent gap.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unreadable_checkpoint_leaves_the_host_alone,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::a_refused_chat_overrides_an_earlier_exit,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::malformed_blobs_are_unreadable,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::corrupted_and_truncated_blobs_never_panic,
test:claude/mod.rs::adoption_checks_allow_writes,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_hostile_driver_state_is_refused,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_damaged_prompt_id_costs_one_event_or_the_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::unreadable_events_become_one_notice_and_the_rest_are_kept,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_saved_input_refusal_never_reaches_a_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_large_tool_events_are_kept_fitted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_full_tool_body_is_fitted_valid,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_full_body_of_cut_diffs_is_fitted_valid,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restore_refuses_unbounded_counters_and_identifiers,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restore_refuses_a_state_whose_parts_contradict_each_other,
review

### R-PS4ZX: Compact checkpoints

Keep only bounded operation identity, dispatch and recovery evidence. A reading and its source give way together before
settings or operation state.

Reserve nine messages per Claude step. Allow one host input plus 1 KiB for up to eight denials when a turn ends or is
interrupted.

Keep at most 64 unread Claude input UUIDs, each paired with one sent, unread prompt in the record. Keep prompt text in
the existing queue and journal. A saved adapter command must still fit one 1 MiB frame including its newline.

Keep at most 256 recent Claude reply and retry event IDs together for duplicate detection and 256 completed text blocks
for retraction. Ignore unknown or evicted retraction targets. Refuse more than 256 pending text blocks in one attempt.
Bound each identifier to 256 bytes. Keep reply text only in the transcript.

Keep up to 256 open Claude root calls, including IDs reserved before a start, and 256 recent result envelope IDs. Bound
IDs, including assistant message UUIDs, and tool names to 256 bytes. On overflow retire the oldest open call without a
finish time and warn that the work may continue.

Keep at most 256 Claude tasks and 256 recent task event IDs for duplicate detection. Bound each ID, role, description
and progress line to 256 bytes. Evict settled entries unless an open call still needs them to match a receipt and
notification or a pending approval needs the child's run number. If ongoing work and pending matches fill the table,
keep them and report incomplete coverage on overflow.

The host refuses a checkpoint over 16 MiB, and a refused checkpoint would stall write-ahead delivery (R-650Q4), so the
budget (12 MiB) stays well below that. Trimming the transcript past its 2 MiB / 8192-event bound always drops the oldest
events first and marks the drop, including startup checkout-preparation notices while the run is starting or failed
(R-8SQ2T). Snapshots of a starting or failed run still reserve a bounded prefix of any current-run startup notices
remaining in the transcript ahead of the newest suffix (R-ZE9PQ, R-6A50T). A checkpoint that would exceed its budget is
a bug, never a reason to stop checkpointing. Omit optional context first, then shed the oldest transcript until it fits,
ahead of the state the agent's protocol needs. A single event is cut to fit its own bound, with one exception: a
permission request is shown and held whole (R-2G0T3), and only the transcript's record of it is cut. A waiting question
is held whole too, beside the permission requests, and its bounds (R-7KWMV) keep all of them together small. Its
resolved event, the whole form with the answers, fits one event's bound by those bounds and is never cut. The saved
questions, the agent's own property names and option values included, take at most 128 KiB together. Hold what is saved
of an ACP `/clear` candidate's settings, the newest update beside them, its commands and its warnings (R-BWGME) to 2 MiB
encoded together, and drop the clear past that. It comes on top of the run's own, which are kept whole. Apart from
optional context, the session's meta and plan are kept whole by the driver, which resolves a launch's or a clear's
settings against the whole lists (R-A6JEC), but an update viewers are sent live gives way in the order a snapshot's
state does (R-ZE9PQ), since one past the stream's bound would end every viewer's attachment. Neither is kept in the
transcript: every snapshot carries the current meta and plan beside it, so a kept update would only take room, and a run
of large ones could push a conversation clear's warnings (R-650Q4) out of every snapshot. A restore drops one an earlier
build kept there.

Split oversized reply and thought appends into events with increasing revisions of the same item. Cut a replacement to
one marked excerpt instead. Merge adjacent appends only within one item and the event bound, keeping the first piece's
replacement flag and the last piece's revision and observation time. A replacement removes every retained piece of the
item before charging the new text against the transcript bound. It takes the first piece's place, or the end if no piece
remains. An empty replacement leaves no row. Neither removal counts as trimming.

Track up to 256 Codex items. Evict closed items first. If all are open, warn and retire the oldest, cancelling its tool
without a finish time or withdrawing its answer preview. Share 64 KiB across previews, running commands and tool output.
Allow up to 8 KiB each for a shortened title's command and for the output tail. Mark omitted output even when no room
remains. Before fitting a nonempty replacement, suppress it if it matches the complete retained text. After trimming,
require the first retained piece to be a replacement for this comparison. Mark the first fitted piece of a new Codex or
Claude text stream as a replacement in retained history only. A live append still adds text without cancelling a
gesture. Always forward a withdrawal. Never keep a copy of a withdrawn answer in the driver. Keep up to 256 withheld
reply keys separately across eviction and adoption. On overflow warn once and withhold further answers until a
successful conversation switch. Still send withdrawals for earlier answers (R-ZE9PQ).

A tool call event is measured as the whole encoded event. Paths, labels and escaped text count toward the bound. If a
readable tool event still exceeds the byte limit after its text is shortened, keep the paths that fit and at most 64 of
the parts that fit. An older checkpoint can already hold the full list the stream allows (R-77XBE). Parts left out, then
or when the agent's own content was first held to 64, are counted in `omitted_parts` (R-BGGMT). So are parts of an ACP
call's content that Farhelm can't read or show, such as an image, a terminal or a malformed diff. A call with an
unreadable diff gets no totals, since they couldn't cover it. Permission requests with such content are still cancelled
whole (R-2G0T3). Paths left out are counted in a text part at the end of the body. A part whose path the stream can't
carry is left out uncounted. A call restored without `diff_totals` never gets them from what is left of it. If an older
build's text at the end of its body counts parts left out, a restore moves that number to `omitted_parts`. An older
checkpoint's text about a cut diff (R-BGGMT) stays last, uses up none of the 64 and never counts as left out. An update
that carries no body says nothing: its paths are cut without a count, since a body added to hold one would replace what
the call's drawer shows. That cut is made before the event is kept or shown. A new body on an update or finish
supersedes the previous update's body for the same call, even across updates to other calls. Keep independent title and
location changes in their original order. Removing a superseded body does not count as trimming. A restore fits the
retained events again, whichever build wrote them.

Count the lines in a supplied patch before shortening it (R-BGGMT). Keep the operation, paths including any move
destination, and proposed, applied or failed status. Mark a shortened patch as truncated outside its text. A cut marker
inside it could be mistaken for a line of the edit.

Messages not yet written to the agent are bounded too (2 MiB and 4096 messages), whoever makes them: a viewer or another
agent, and the driver's own replies to the agent's requests. Every step that can make messages (a line of the agent's
output, an output gap, the last line when its output closes, the protocol's start, settling restored permission requests
with unusable choices or an adopted format 11 switch, a request timeout, a viewer's input) is taken only while room for
the driver's worst case for one step remains under both bounds. For ACP that worst case is a message of the step's own,
a cancel, an answer to each of the 8 permission requests and a cancellation of each of the 8 questions it may hold, and
the 16 held prompts one step can let go (a permission answer, cancelling such requests, a form's answer or withdrawal, a
stop, one that gives up a clear included, a turn's end, an output gap, the session opening or a finished conversation
clear or one given up releases them), whose size the queue's 128 KiB bounds; the conversation ID they carry is held to
128 bytes (R-A6JEC). So no checkpoint records more than a later runtime can read (R-HADPJ). An ACP agent that takes a
prompt mid-turn gets each prompt at once, outside R-D4659's queue, so this bound and R-ACCKR's on unread prompts limit a
flood of them.

Reserve 20 messages and 1.5 MiB per Codex step. One step can settle eight permission requests and eight forms, send an
answer or interrupt, release a prompt or steer, check a switch and look up one child's metadata. Allow 1 MiB for the
prompt and 512 KiB for the rest, including a grant of at most 256 KiB or a form reply with up to 64 KiB of viewer input
and the saved question IDs. A single request must fit one host input including JSON escaping and the newline (R-44FSA).
Refuse an oversized opening before recording it. Keep at most 32 outstanding client calls. Child lookups leave three
slots free for a switch read, a prompt or steer and an interrupt. Skip the switch read if it would take either of the
last two slots (R-A6JEC).

For Codex, limit the eight pending permissions to 256 KiB encoded and the eight forms to 64 KiB. Drop optional
permission times before refusing on display size. The saved forms including answer keys get 128 KiB and all saved
requests together get 512 KiB. Refuse the new request whole on overflow. Keep at most 256 edit proposals of at most 256
KiB each and 512 KiB together. Track up to 64 children and 64 commands, with child labels and assignments each limited
to 256 bytes. Report incomplete coverage on overflow (R-N0Z5E).

Keep at most 64 distinct MCP startup failures for the current root and 64 across opening candidates (R-GB1W8). Evict the
oldest first in each set. Bound each key by the conversation ID limit and a fixed-size identifier for the environment
and server together. Keep only a safe label of at most 96 bytes and whether to suggest signing in alongside the key.

The prompt record normally keeps up to 80 open prompts and 64 settled ones. The refusal at 64 sent and unread limits new
admissions only. It must still be possible to release the whole queue. Formats 1–9 could have as many as 4096 unwritten
messages before that queue. Allow up to 4112 open prompts to accommodate those older sends, even after a new checkpoint
and even after the host reports the writes, until the prompts settle. The undelivered list has its own limit of 128
prompts and 1 MiB encoded, including file paths.

Without room for the driver's worst case, refuse input from a viewer or another agent, saying the agent is not reading
its input. A stop aimed at the queue, or at a prompt still waiting when the stop asks for no cancellation, sends the
agent nothing and is still taken (R-HCKBW). A stop that would cancel something is refused. The agent's output instead
waits: the runtime stops at the first line it cannot take, its line assembly exactly as it was, and takes nothing more
of what the host sends (output, gaps, the agent's exit, its streams closing) while it keeps settling what the host
reports written and keeps writing the waiting messages in order, so the record drains as the agent reads. Other viewer
input is refused while the output waits, so it cannot keep the record from draining. It is refused too until restored
permission requests with unusable choices are settled (R-2G0T3), so no input acts on a request viewers are not shown.
Likewise refuse it until an adopted format 11 switch awaiting confirmation settles (R-AE47K). Once the waiting messages
are down to half of the room one step leaves under each bound, the runtime checkpoints at the deferred position (the
line's start for a partial Codex reply) and reads the host's journal again from there (agent host R-00SKY, R-7ZG3F), on
the same state, with its viewers still attached: every request is answered once, none twice, and output the journal
trimmed meanwhile is an ordinary gap (R-2G0T3). A checkpoint taken while the output waits lets an adopting runtime
continue on the same line unless the journal lost the prefix. An agent that stops reading for good leaves its output
waiting; once its input closes (the agent ended, and nothing it started still holds its stdin), the host discards the
waiting messages, each discarded message is reported lost (R-650Q4), and the rest of the output, the exit included, is
read. Until then the agent's exit is not read either, so a session whose agent ended while something it started still
holds its stdin keeps its last status (Running, say) until that input closes or Stop ends the process tree (accepted
gap). After a flood that can be many warnings, and the transcript's bound may push older history out for them.

enforced_by: test:codex/requests/tests.rs::the_grant_has_its_own_byte_bound,
test:acp/tests.rs::unshown_tool_parts_preserve_only_known_diff_totals,
test:acp/tests.rs::an_edit_with_an_overlong_path_still_counts_toward_the_total,
test:transcript.rs::an_uncounted_diff_stays_uncounted_through_the_event_bound,
test:claude/replies.rs::bounded_reply_history, test:claude/tools.rs::bounded_open_tools,
test:claude/mod.rs::root_denials_precede_the_next_prompt, test:claude/mod.rs::root_request_cannot_replace_a_call,
test:claude/tasks.rs::bounded_task_activity, test:claude/mod.rs::pending_approval_pins_task_identity,
test:codex/requests/tests.rs::overflow_preserves_every_earlier_wait,
test:transcript.rs::a_replacement_rewrites_only_its_item,
test:transcript.rs::an_oversized_replacement_stays_one_revision,
test:codex/projection/tests.rs::withdrawals_survive_eviction_and_adoption,
test:codex/projection/tests.rs::withholding_overflow_stays_closed_until_clear,
test:transcript.rs::a_patch_excerpt_keeps_whole_counts_and_status,
test:codex/projection/tests.rs::command_output_keeps_the_tail_until_a_gap,
test:codex/tests.rs::escaping_cannot_overflow_the_host_input_budget,
test:codex/tests/switch.rs::one_echo_can_write_a_read_a_steer_and_a_child_lookup,
test:codex/tests.rs::mcp_failures_evict_the_oldest_attempt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::saved_choices_wait_for_catch_up_and_room_before_releasing_prompts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_live_loop_settles_a_saved_request_after_a_deferred_adoption,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::startup_notices_trim_oldest_first,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::input_is_refused_before_unwritten_messages_outgrow_a_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_huge_meta_or_plan_update_is_cut_to_the_event_bound,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_transcript_keeps_no_meta_or_plan_updates,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::huge_advertised_settings_after_a_clear_reach_viewers_and_keep_its_warnings,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_carries_a_model_the_live_cut_leaves_out,
test:runtime/tests.rs::a_candidate_adds_at_most_two_mib_to_a_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::agent_output_waits_at_the_first_line_without_room_under_either_bound,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_step_that_lets_every_held_prompt_go_waits_for_room_for_all_of_them,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_while_output_is_deferred_comes_again_when_it_resumes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_last_line_without_room_waits_with_the_closing_and_the_exit_behind_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_flooding_agent_is_read_again_once_it_reads_its_input,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::no_step_sends_more_than_the_declared_bound,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_oversized_body_sheds_its_oldest_transcript,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_full_checkpoint_omits_only_context,
test:checkpoint/tests.rs::a_full_codex_checkpoint_omits_only_context,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_transcript_drops_its_oldest_events_past_its_budget,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::oversized_events_are_split_or_cut_to_fit,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_largest_answered_question_is_kept_whole,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_tool_event_fits_the_bound_whole_paths_and_escaping_included,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_cut_call_keeps_its_totals_through_the_event_bound,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::unused_room_goes_to_long_parts_in_any_order,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::long_replacements_start_together_near_the_first_difference,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::only_a_restore_recognizes_the_old_part_count,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_cut_sentence_stays_last,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_drawer_counts_parts_that_only_the_request_keeps,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_change_too_long_to_show_keeps_its_first_lines_and_says_so,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::an_enormous_line_is_cut_without_moving_the_change,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::large_tool_events_and_their_request_survive_a_checkpoint_as_shown,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_full_tool_body_is_fitted_valid,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_full_body_of_cut_diffs_is_fitted_valid,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_checkpoints_large_tool_events_are_kept_fitted

### R-650Q4: Write-ahead delivery

A manual compaction can change the agent's context without a prompt or an answer in the transcript. Keep its identity,
dispatch position, original deadline and necessary adapter evidence through adoption. Replay journal evidence before
applying deadlines. Do not infer success from idle or replay a request the host might have accepted. Invalidate a staged
estimate on missing output, loss of the agent, Stop, a model change or a change of run or conversation. Settle missing
evidence with explicit uncertainty after a bounded wait.

Persist the intent, replacement or cancellation and dispatch boundary before reporting success. Bind dispatch to one
live conversation. Invalidate undispatched requests when authority expires. Reconcile a dispatched request by ID and
authoritative evidence on recovery. Withhold unsafe work while an outcome is uncertain. Never resend an ambiguous
change. Stop remains available.

Each Claude (Farhelm) prompt write pairs the private submission ID with a fresh SDK input UUID. Only the UUID goes to
the adapter. Retain that association across adoption. Never retry on timeout.

Each Codex prompt write carries the submission ID and a separate supervisor-minted ID for `clientUserMessageId`
(R-QEZRK). Only the second goes to Codex. It must fit a stream ID and be unique among the outstanding writes. A reply
timeout never authorizes a second attempt.

On a Codex clear, checkpoint the switch with the old root's unsubscribe and any first prompt for the new one. Hold both
writes until the old capture has been withdrawn (R-K32D7), even when an adopter finds the writes already recorded on the
host. A failed unsubscribe warns without undoing the switch.

On a Codex protocol failure (R-3CZP5, R-GB1W8) settle the prompts against their delivery positions before withdrawing
all unsent messages except cancellations. Keep the prefix already handed over. The host can still write it. Assign
positions again to the remaining cancellations and checkpoint before handing them over, including a final interrupt.

Taking a message's bytes for the host and marking it handed over are one step under the runtime lock, which a close also
takes. A Restart can therefore tell what was never handed over from what may have reached the agent. A local refusal
before sending undoes the handoff and counts the prompt as undelivered if the runtime learns of it before closing. If
the close wins, the handoff stays uncertain. After the close no new handoff starts and no late event can release a
waiting prompt. Output or a gap passed over because of the close still counts as unread for marked Replace (R-M429Y).

A message lost to a broken stdin is shown as a notice. A prompt also goes on the undelivered list (R-ACCKR). Nothing is
resent on a guess (the R-PXT0D spirit). Each recorded message carries where its bytes start in the host's input stream.
A new runtime settles the record against the positions the host reports: a message wholly written leaves the write-ahead
record (a prompt can still be unread, R-ACCKR). One the host never accepted is sent again. One the host accepted but has
not yet written is waited on, not sent again, unless the agent's stdin has closed, which loses it with a notice. An
orderly supervisor stop leaves the host running with its unwritten input (R-4TAK1); a host's own shutdown, at Delete or
Restart, drops it.

A runtime replaced after a lost connection is rebuilt from the stored checkpoint. For outbound user messages other than
prompts, including question responses and setting changes, give one warning for each the replaced runtime had no
confirmation of saving. Compare unsaved prompts by ID with what the checkpoint actually holds. The host may have saved
one even if its reply was lost. A newly accepted prompt missing there could never have gone out. List it as undelivered,
whoever sent it (R-ACCKR). Use the same evidence from the closed runtime when reopening after a failed Delete or
Restart.

If a conversation clear was in flight at the rebuild, the new conversation's transcript carries those warnings too
(R-BWGME), and a `session/load` replay that takes the transcript's place gives them again after it, as it does every
warning the run gave before the replay began (R-ACCKR). Like any notice, these warnings can be lost if the connection is
lost again, or the supervisor restarts, before a checkpoint holding them is accepted.

A removal from the queue at the user's request, a retraction (R-HCKBW), sends the agent nothing, so only an accepted
checkpoint makes it stick: a runtime rebuilt from an older one still holds that prompt and sends it in turn. So the step
that removes it asks for a checkpoint at once, and until the host accepts one holding it, the runtime shows viewers
nothing of that step or any later one and refuses a new attach, to retry (R-ZE9PQ). A connection lost first takes the
unshown events with the replaced runtime, so nobody was shown a removal that did not hold. If the prompt still waits,
the replacement shows it waiting again and the user can take it back again. After process restart only the accepted
checkpoint and journal remain. Never repeat a retraction on replay.

When a checkpoint first holds a prompt as waiting or sent, announce its ID with that checkpoint's acceptance count
(`PromptsSaved`, R-ZE9PQ). Also announce an ID when a checkpoint first holds its entry on the undelivered list, even if
it has since left the record. The saved queue update alone confirms a take-back. Saving a loss without its text does not
release the viewer's copy. A prompt accepted after the checkpoint was taken is still unsaved, even if its queue update
or echo has reached the viewer.

A conversation clear's request (R-BWGME) is one of these messages: it asks for a checkpoint at once, and lost (to a
broken stdin, an agent that ended, or a replacement that never held it) it is a warning like a lost prompt's. A clear
whose request, or setup step, is lost to a broken stdin, seen live or by an adoption, ends there or is dropped, as
R-BWGME says. Giving up on a pending change (R-HCKBW) asks for a checkpoint at once. A runtime rebuilt from an older one
shows the change as pending again.

A broken stdin while the session is still starting fails the start (R-N0Z5E): the start can never be relied on, since
the host discards every later byte too (agent host R-2EFTN). It fails only once the agent has stayed alive five seconds
past the loss, as a closed stdout does (R-8SQ2T), because an agent that is ending breaks its stdin on the way out: one
that ends within that time, as a user's Stop during startup ordinarily does, ends as any start cut short does, so a Stop
still reads Exited (R-BDDCN, R-158VX). An adoption that finds the host's stdin closed during startup counts the same,
whether or not the lost message is still in its record.

enforced_by:
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::permission_receipt_waits_for_the_covering_checkpoint,
test:claude/mod.rs::adoption_preserves_claude_question,
test:runtime/tests.rs::claude_adopts_the_second_turn_without_repeating_input,
test:runtime/tests/codex.rs::a_candidate_and_its_first_prompt_survive_both_commit_boundaries,
test:codex/tests.rs::recovery_never_leaves_an_unsent_mutation_in_flight,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_sees_each_handoff_atomically,
test:checkpoint/tests.rs::codex_prompt_writes_require_distinct_client_message_ids,
test:runtime/tests.rs::withdrawing_unsent_messages_preserves_the_handoff_and_the_interrupt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_runtime_never_releases_a_waiting_prompt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_adoption_cannot_release_a_held_prompt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refused_handoff_never_becomes_an_uncertain_delivery,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_drops_a_clear_even_during_handoff,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::deferred_output_can_predate_a_live_acknowledgement,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refusal_after_close_leaves_the_run_frozen,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::flush_settles_a_locally_refused_prompt,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::reconciliation_settles_each_message_against_the_hosts_positions,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_message_settled_during_the_child_pin_is_settled_by_the_adoption,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_start_whose_input_breaks_fails_unless_the_agent_ends,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_live_agent_that_stops_reading_its_input_fails_its_start,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replacement_learns_what_no_accepted_checkpoint_holds,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_lost_clear_is_not_offered_for_a_blind_retry,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_saved_notice_covers_only_its_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_reopened_runtime_recovers_unsaved_input,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unsaved_take_back_can_be_tried_again,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::replay_can_release_a_prompt_before_a_take_back_is_saved,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_reaches_viewers_once_a_checkpoint_holds_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::two_retractions_survive_only_as_far_as_the_accepted_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replayed_opening_keeps_each_lost_prompt_warning,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_agent_ending_while_clearing_is_an_ordinary_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_the_host_discards_ends_in_the_old_conversation

### R-2G0T3: Permission requests across reconnects

**Claude (Farhelm).** Two live callbacks with the same SDK request ID end the exchange even when the second request
would be refused. A tool call ID alone doesn't identify a callback. After settlement a new callback needs its own
answer. Only an omitted `agentID` means the root. An `mcp__` tool needs both the server name and its configuration
source. A server tool named `AskUserQuestion` isn't a built-in question. Deny a malformed action by its valid callback
ID without ending the conversation. Warn without quoting private input. Keep the SDK's prompt and matching ask rule
separate from the action. The rule can name an alias and come from a different source than the server. Keep the session
folder, requesting agent, tool, server details, blocked path, prompt, reason, rule and complete input together whenever
supplied. Charge the quoted request against the pending permission budget. Never shorten it to fit.

For built-in Read, Edit and Write require an absolute file path. Read can include a nonnegative integer offset and
limit, a nonempty page range string and the large file flag. Farhelm passes the range through unchanged. Edit needs
distinct original and replacement text and can specify whether to replace every match. Write needs the entire contents.
Glob and Grep need a pattern. Preserve an omitted search path. Require nonempty strings without NUL for the pattern,
path and Grep filters. Grep also accepts its output mode, boolean flags and nonnegative integer context, offset and
limit options.

NotebookEdit requires an absolute notebook path and the complete source string, even on deletion. Replacement (the
default) and deletion need a cell ID. Insertion needs a cell type and can omit the ID to insert at the beginning. Accept
only `code` or `markdown` when a type is supplied. A supplied ID must be nonempty, free of control characters and at
most 256 bytes.

WebSearch needs a query. Its allowed and blocked domain filters are lists of strings. At most one can have entries.
WebFetch needs a prompt and an HTTP or HTTPS URL without spaces, control characters or backslashes. Require a valid host
and optional port without userinfo as in `check_base_url`. Keep the path, query and fragment. The optional offset is a
nonnegative integer. Require nonblank strings without NUL for the search query, filter entries and fetch prompt. Show
the exact input without opening the URL.

Built-in Bash needs a nonblank command without NUL. Accept an optional description, background flag and positive integer
timeout in milliseconds up to 600000 (7200000 in the background). Decline requests to disable the sandbox or allow
additional domains. Explain that the command may run outside the session folder.

Deny unknown fields. A root request requires an uninterrupted turn and, for a dispatched prompt, confirmation of the
host write. This doesn't establish pickup. Link by the supervisor's call ID (R-5B6V2). Refuse a name mismatch or a
reservation without room. A withdrawal alone leaves the reservation for a possible start. Drop unstarted reservations
when the turn ends. Deny pending root requests when the turn ends or is interrupted or when the linked call ends, is
retracted or is evicted. Keep each request independent even when children share a tool ID. A child request alone leaves
the root open to prompts. Deny other actions, requests requiring decline by default and requests before setup completes.
Keep up to eight pending decisions and outstanding Allow receipts combined. Pending requests share 256 KiB. Only the
live adapter callback can apply Allow once, with the unchanged input and no saved grants. A Stop targeting that request
denies it alone. Checkpoint the choice with the reply (R-650Q4). Withdraw on callback cancellation, failure, lost output
or exit. Warn if the adapter declines an approval or the exchange ends without confirming it. Receipt doesn't mean the
tool ran.

A hook can refuse a tool before Farhelm sees a request. Use the result's denial list for the summary. It doesn't
identify the requesting agent, so don't link a denial to a call by tool ID alone. Preserve evidence of a missing safety
verdict even when the list is cut. A successful reply can carry an error for that reason.

**Codex (Farhelm).** Keep one table of pending server requests per run, forms included (R-FW5K0). A second request with
an outstanding server ID makes a reply ambiguous, even from another thread or for an unsupported method. Fail the
exchange without answering it. Give each request a fresh local handle even if Codex reuses an ID after settlement.
Accept one answer to that handle from a current viewer. Checkpoint its removal with the outgoing reply (R-650Q4). Never
infer permission from a transcript entry.

Require the exact thread, active turn and item. Accept requests only on an uncancelled root turn or a live turn of a
verified child (R-ZE9PQ). Identify the child on its requests. Warn on unsupported actions without echoing private
request data.

- Decline command approval, including retries and writing to stdin. The stable connection cannot establish the full
  `additionalPermissions` and `availableDecisions`. A network approval context alone doesn't establish the port. Use
  decline if offered or the list is absent, else cancel if offered, else method not found. Never amend policy.
- For `item/fileChange/requestApproval`, require absent or null `grantRoot` and a complete in-progress file change under
  that thread, turn and item. Show every proposed operation, path, move destination and patch. Offer only one
  application, decline or cancellation. If an update changes the proposal or makes it impossible to check, decline
  affected requests and warn. Never apply a choice to a replacement patch.
- For `item/permissions/requestApproval`, show the working directory, environment, reason and full scope supplied. Allow
  only an explicit subset for this turn. Preserve all restrictions. Support network access and literal absolute
  filesystem paths with read, write or deny access. Deny the whole request for unsupported restrictions, patterns, named
  paths or unknown scope. Denial returns an empty grant.

Withdraw a request on `serverRequest/resolved` for its thread and typed ID. This says nothing about the answer. Withdraw
outstanding requests when their item or turn finishes or their child goes away. Retire outstanding requests and stale
proposals on protocol failure or loss of journal output. Warn about the loss. None of these withdrawals sends an answer.

**Lost Codex output.** A reconnect with intact journal replay needs no history read. A journal gap or a dropped
oversized or malformed message can hide a permission change. Mark the open turn uncertain, retire pre-gap decisions and
stop dispatching prompts. Invalidate any outstanding switch read or retry and settle the check as unverified, keeping
the last saved pair (R-A6JEC). Fail the run during setup, a clear or another recovery, or with a prompt, permission
answer, form response or clear still awaiting handoff (R-650Q4). Otherwise retire running tool observations, invalidate
outstanding child lookups and mark worker coverage incomplete (R-N0Z5E). Refuse setting changes and clears until
recovery finishes.

Read only the current root. Page through `thread/turns/list` and each selected turn's `thread/items/list` in descending
order with each list's own `nextCursor`. Include the open turn and newer turns. At rest stop just before the last known
completed turn. Require that boundary if known. Without one on a resumed root, take only the newest turn and only if it
is running or, for an outstanding start, contains that exact submission (R-ACCKR). Never replay old conversations. Allow
24 pages, 16 turns, 128 items and 128 live item keys. Include the final metadata-only `thread/read` in the 2 MiB limit
on encoded results and the 15-second deadline. Fail visibly on exhaustion or inconsistent history.

Require the same persistent root, folder and provider. Merge oldest first by turn and item (R-ZE9PQ), without
observation times. Preserve live updates received during the scan, except that a withheld reply still withdraws its
text. If the turn ends during the scan, keep it open for the steers it accepted until their own items arrive, the
history is merged or another turn starts (R-ACCKR). An unfinished reply can continue under its key. A command's own
completion can supply an undated result even without its start. A turn ending alone proves nothing about the command.
Never recreate a request, grant, prompt write or worker from history.

Continue processing live requests. Until a fresh root settings update passes R-3CZP5, refuse grants and form answers.
Keep stops and negative permission answers available. Require the final activity report to agree with the open turn or
its absence. For every reported wait require a live blocking request of that kind on that root turn. If only permission
evidence is missing, wait for it through the original deadline. The history reads cannot elicit a settings report. Never
resume a live thread to force one. If the deadline expires, a submission still has no answer or receipt at the end of
the scan, or activity cannot be reconciled, fail visibly even if history repaired the transcript. Only after all checks
pass may the queue run again.

**ACP.**

Replay feeds every byte the host kept after the checkpoint through the protocol driver, so a permission request the
host's journal retained is pending again after a restart. When the journal evicted output the checkpoint had not yet
covered, the runtime knows it has a gap: a request it held may have been answered or withdrawn inside it, so it is
withdrawn with a notice. A gap also steps the count that request IDs come from, as it does for tool calls and with the
same accepted cases (R-5B6V2), so a request after a gap does not take the number of one lost in it. An answer sent
before a rebuild is refused whatever its number (R-HCKBW). In a ready session, or while a conversation clear runs
(R-BWGME), a gap also retires every pre-gap running tool call (clearing its kept action and reporting it cancelled
without a finish time, R-5B6V2, R-MG4R6) and engages the lost-tool-state guard (persisted from checkpoint format 7,
R-AE47K): any subsequent permission request whose call is not currently tracked as running (including one with no
`toolCallId`) is cancelled at once with a warning naming the loss cause, while a call freshly started after the gap by
`tool_call` proceeds normally. The guard survives a mid-turn superseding prompt (`TurnEnd::Superseded`, R-S4ME6), a
cancel that ends the turn here before the agent answers, and an idle-session gap. It clears only when the agent answers
the prompt of the turn that is open here when the answer arrives, or when a `/clear` switches, as below (R-BWGME). A
late answer to a turn already ended here can show a read (R-ACCKR) but never clears the guard (R-S4ME6), so after such a
cancel, a superseding prompt or a loss in an idle session, a later turn's answer clears it. A gap also makes the turn in
progress uncertain: a cancel then ends it locally rather than waiting on an agent whose turn may have ended inside the
gap. In a ready session, a gap also retires every mode or setting change the user asked for that the agent has not
answered, with a warning that whether the agent made it is unknown: its answer may have been inside the gap, and while
one waits a conversation clear is refused (R-BWGME), so an answer that never comes would refuse every later `/clear`
until Restart, or until the user stops waiting for it (R-HCKBW). Such a stop retires the changes it names the same way,
with a warning that says so. A late answer to a retired change is ignored by its ID, one read after the gap included (a
reconnect's replayed tail, or the answer to a change not yet written when the gap came). A retired live permission
change to a mode that does not ask keeps a possible-bypass warning and leaves the current mode unknown, without firing
the observed YOLO latch (R-3CZP5). Only a switch from before live permission requests counts as made, with a second
warning. The session then records the last such mode ID as current (display as in R-3CZP5) and the YOLO latch fires as
if the agent had answered the retired switches in order, since it may have made them. A clear's setup steps follow
R-BWGME instead. A stdout line the runtime drops for running past its 4 MiB bound can be lost output too: it may have
been the answer a start or a conversation clear (R-BWGME) waits on, which would otherwise never come. Unless it counts
as a notification, it is handled as a gap at that point in the stream, except that the transcript shows the warning that
a message was ignored rather than a gap. A line counts as a notification when its first bytes show a JSON-RPC message
with a method and no ID ahead of its payload, unless the method is `session/request_permission` or `elicitation/create`,
whose ID may follow the payload, or the bytes Farhelm kept of the line show a complete JSON object followed by
non-whitespace bytes, which may be another message. Only the first bytes of a line dropped past 4 MiB are kept, so text
after a longer update is not seen there, and the line still counts as a notification. A notification answers and asks
nothing, so an agent's large update—which a `session/load` replays on every Restart—neither fails the start, withdraws a
pending request, retires pending setting changes, nor marks turn continuity uncertain; in a live conversation, however,
it may have carried a `tool_call` or `tool_call_update`, so dropping it clears kept actions on running calls and engages
the lost-tool-state guard alongside its warning. A conversation is live from the request that opens or resumes it until
the run ends or fails, through its setup and a running conversation clear (R-BWGME), except while a `session/load`
replays it, since those messages are about the earlier run's calls. A loss before the first turn therefore lasts until
the agent answers a turn or a `/clear` switches. A loss while a clear runs stays on in the old conversation if the clear
is dropped. If the run switches, a loss from before the agent named the new conversation is forgotten, and a later one
lasts until the agent answers a turn there. A tool message during an ACP clear's setup that names the candidate or no
conversation counts as such a later loss. Lost output always drops a clear that has not switched (R-BWGME). A whole
message that is the first line after lost output is still read, whatever it is, so it is not lost with the partial line
before it.

The driver tracks at most 256 tool calls, and when another needs a place it evicts the oldest ended one, or the oldest
running one when all of them run. In a live conversation, evicting a running call engages the lost-tool-state guard too,
silently: a request about that call would otherwise look like one about a new call and be shown without what the call
was reported to do. The remaining 255 tracked calls keep their kept actions, so requests about them proceed normally.
Evicting an ended call does not engage the guard: a request under its agent ID is then taken as one about a new call.
Accepted gap: if Farhelm had ended that call, such a request shows only what the request gives.

Keep the exact action with each pending request across checkpoints, independent of transcript trimming. If an older
checkpoint cannot establish the action, withhold approval and explain why. Every snapshot lists the pending requests
whole beside the queued prompts (R-D4659), within the stream's bound (R-7KWMV), so the runtime holds at most 8 requests
and 256 KiB of them. On admission (including the candidate), restore and re-checkpoint, sum the encoded sizes of the
individual snapshot `PermissionRequest` objects. Array brackets and commas count only against the enclosing message
bound (R-7KWMV). If the exact requests fit without their times, omit optional times across the list as needed. This
never changes the action, options or target of an answer. If a request still exceeds either limit, answer it cancelled
at once, with a warning.

A request carries the whole action it asks about beside its options: the title, the paths and the body (a diff, a
command), as the agent gave them, except that a diff drops identical lines around its change as R-BGGMT sets out, and
never cut to the transcript's event bound, so a viewer needs nothing from the transcript, whose copy of the call may be
cut or trimmed away. Only the display fields ACP defines count (the title, content and locations); `rawInput` and
`_meta` never do. `rawInput` has an agent-private schema that Farhelm cannot render faithfully (R-K9N6P), and `_meta`
carries vendor metadata routinely sent alongside standard display fields, so a request that carries either is not
cancelled for it. Accepted gap: action parameters placed solely in `rawInput` or `_meta` (without appearing in the
title, content or locations) are not shown before Allow. A field the request leaves out is what the agent last reported
for that call while it runs (for the title, the call's own title, below); the driver keeps each running call's action
whole for this, at most 256 KiB for one call and 512 KiB for all of them, and a call past either keeps none. So a
whole-file diff of a large file fits when its change is small, and one whose kept lines pass the bounds is cancelled.

A call's own title is the one the agent's `tool_call` and `tool_call_update` messages last gave it, or, for a call no
such message has given a non-empty title (one a request started, say), the first title a held request gives it, since
there is no title of the agent's for it to hide; a request whose title is empty, or absent, shows generic words.
Otherwise a request's title never becomes it, though ACP makes the request's title the call's and the call's drawer
shows it; a request's paths and body do replace the call's. A request that gives its running call a title other than the
call's own (a short summary over a call whose title is the command it runs, say) carries the call's own title, whole, as
the first part of its body, then an empty part when more body follows, so the command the user approves is on screen and
does not run into the call's output. A later request about the call shows the call's own title again: as its title when
it gives none, and ahead of its body when it gives any other, so an earlier request's summary never stands in for a
title the agent's call messages gave. These parts count toward the bounds above, and a request they would take past 512
parts is cancelled. A request about a running call whose action was not kept is cancelled whatever fields it gives,
until the agent's own update gives the call's whole action again: the driver does not know the call's own title then, so
it cannot tell whether the request's title hides it. A `tool_call` for a call still running is such an update: a field
it leaves out stays as last reported, and when the action was not kept, only one giving the title, paths and body makes
it known again. Only a new call's start takes a field it leaves out as empty.

On ACP, when a turn ends other than by a prompt sent during it (R-S4ME6), or output is lost, Farhelm ends the calls
still running and drops what it kept of them, but the agent may still be working on one. While such a call is
remembered, a request about it is answered cancelled with a warning, with or without a turn open, whatever fields it
gives (without one once the open turn's cancel was sent, R-HCKBW). That lasts until the agent itself ends the call or
starts it again; any other update changes nothing. Who ended a call is not saved, so once the driver is rebuilt from a
checkpoint (after a supervisor restart, a lost connection to the agent host, or a Restart or Delete that failed and left
the agent running), every ended call it remembers counts as ended by Farhelm. Accepted cost: a request under the ID of a
call the agent had ended is then cancelled in the same way, also one that was already waiting if the checkpoint does not
hold it yet.

A `tool_call`, or a `tool_call_update` for a call the driver remembers, whose title, paths or body cannot be read in
full leaves that call's action not kept.

A line that starts as a JSON object but does not parse is a damaged protocol message when one of the member names
readable at its start is a JSON-RPC message's (`jsonrpc`, `id`, `method`, `params`, `result` or `error`), or when it
opens with a quoted member name that cannot be read. It is handled as a line dropped past 4 MiB is: as a gap, unless it
counts as a notification. When it counts as a gap, the transcript always says that a message was ignored, however many
stray lines were noticed before (R-GB1W8). A banner or log line that starts with a brace and shows neither is not a
damaged message, so it never fails a start. A stray line that does open with one of those names cannot be told from a
damaged message, so it counts as one and can fail a start. The unfinished last line when stdout closes is not a damaged
message either: the agent's exit, or the closed-output error (R-8SQ2T), settles what still waits. In a live
conversation, three more messages have the effect of a notification dropped past 4 MiB, since the driver cannot tie them
to a call: a damaged notification, any other line that starts as a JSON object but does not parse, and a tool message
without a readable call ID. After one of them no running call's action is kept, and a request that names no running call
is answered cancelled, with a warning, since its call's start may be what was lost. Accepted gap: an update for a call
the driver never saw start is ignored, readable or not, so while the lost-tool-state guard is off a request about that
call shows only what the request gives.

The "exact current action" is the one the request was asked with, fixed when it arrives. A later update to the call
reaches its drawer in the transcript, never the pending request or the option an answer picks; a request about the call
after that one is answered shows the call as last reported. A field a request repeats as the driver kept it for its call
is left out of the drawer's update unless the drawer could have lost terminal formatting or overwritten text (R-TVR0D).
In that case send the repeated body as supplied, even after adoption.

A request whose action cannot be held whole is answered cancelled at once, with a warning naming the cause: a tool call,
or its ID, title, paths or content, given in a form Farhelm cannot read, a path the stream cannot carry, content it
cannot show (a terminal, an image, a diff whose new text is missing or not text, or whose old text is neither text nor
null), more than 512 paths or parts, more than 64 options, an option whose wording is over 1 KiB, an option with a
missing, empty or whitespace-only label, or with a missing, empty or duplicate agent answer ID, more than the bounds
above, a running call whose action was not kept (told apart from one with an earlier report Farhelm could not read or
show), a call that counts as ended by Farhelm, or an unestablished call while the lost-tool-state guard is active
(naming whether an output gap, a message that Farhelm had to ignore, an evicted running call, or tool activity during an
ACP clear's setup caused the loss). A title, paths or content given in a form Farhelm cannot read never counts as left
out, though a null does: in a request it cancels the request, and in a `tool_call` or `tool_call_update` it leaves the
call with no kept action. A request restored without its action (one adopted from a format 1 or 2 checkpoint, which kept
its title alone, or from a format 3 to 8 one, whose details are dropped because an older build may have misread,
shortened or lost them, R-AE47K) is listed with that title and its refusing options alone, and an answer that approves
is refused; with no refusing option, all are listed and choosing any of them answers the request cancelled, with a
warning, so the ask bar never waits on an answer that can only fail. The adoption that restores such a request from the
older checkpoint adds a warning saying why it can only be refused, or why any answer cancels it, once: a later adoption
of the state it leaves says nothing again. A restored request from any format whose options fail the choice check is not
offered even for refusal. The rest of the conversation stays open. Viewers are not shown the request, and it does not
make the session read Waiting (R-N0Z5E). Once the adoption has caught up and there is room for the step (R-PS4ZX), it is
answered cancelled with a warning, unless the agent has ended, and prompts that only it held back then go (R-S4ME6).

enforced_by: test:codex/tests.rs::recovery_reads_every_accepted_steer_history_shows,
test:codex/tests.rs::a_turn_that_ends_during_recovery_waits_for_history,
test:codex/tests.rs::a_late_reply_during_recovery_leaves_the_turn_to_history,
test:codex/tests.rs::the_last_item_ends_a_turn_held_for_history,
test:codex/tests.rs::a_goal_turn_replaces_a_turn_held_for_history,
test:codex/tests.rs::history_completes_a_turn_before_its_end,
test:codex/tests.rs::a_failed_scan_keeps_the_reason_a_turn_ended,
test:runtime/tests.rs::a_finished_turn_waiting_for_history_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::execute_drawers_keep_the_approval_raw,
test:claude-v1.test.mjs::overlapping SDK request IDs end the exchange, test:claude-v1.test.mjs::permission input
survives JSON and stays fixed through approval, test:claude/requests.rs::origin_and_action_survive_decoding,
test:claude/requests.rs::malformed_requests_remain_addressable,
test:claude/requests.rs::server_names_do_not_identify_questions, test:claude/mod.rs::unchecked_call_is_denied_once,
test:claude/requests.rs::permission_separates_action_from_prompt,
test:claude/requests.rs::root_permission_keeps_the_rule_and_input,
test:claude/requests.rs::permission_charges_the_displayed_action, test:claude/mod.rs::independent_child_approvals,
test:claude/mod.rs::root_approval_joins_the_start_in_either_order,
test:claude/mod.rs::approval_keeps_the_complete_input, test:claude/requests.rs::bash_approval_requires_a_known_shape,
test:claude/requests.rs::bash_refusal_keeps_domains_private,
test:claude/requests.rs::notebook_approval_requires_a_target,
test:claude/requests.rs::web_approval_requires_the_full_request,
test:claude/requests.rs::file_approval_requires_a_known_shape,
test:claude/requests.rs::search_approval_requires_a_known_shape,
test:claude/mod.rs::retiring_root_approval_preserves_child, test:claude/mod.rs::root_denials_precede_the_next_prompt,
test:claude/mod.rs::root_request_cannot_replace_a_call, test:claude/mod.rs::adoption_checks_root_approval,
test:claude/mod.rs::child_approval_budget_and_gap, test:claude/mod.rs::adoption_preserves_the_assigned_approval,
test:runtime/tests.rs::claude_journal_overflow_retires_saved_requests,
test:claude/turns.rs::unchecked_refusals_explain_result_errors,
test:claude/turns.rs::denial_results_preserve_terminal_cause, test:claude-v1.test.mjs::result denials keep safety
outcomes without call IDs or inputs, test:claude/mod.rs::approval_receipt_releases_one_slot,
test:claude/mod.rs::child_write_requires_the_complete_action, test:claude/requests.rs::ask_rule_keeps_its_own_origin,
test:claude-v1.test.mjs::ask rule context stays separate from the tool input,
test:codex/recovery.rs::descending_pages_stop_at_the_open_turn_and_merge_by_both_ids,
test:codex/recovery.rs::live_snapshots_win_except_for_a_withdrawal,
test:codex/recovery.rs::only_a_completed_command_gets_an_orphan_finish,
test:codex/recovery.rs::a_missing_anchor_or_wrong_turn_cannot_extend_the_scan,
test:codex/recovery.rs::active_flags_require_a_live_decision_on_the_same_turn,
test:codex/tests.rs::recovery_preserves_only_a_fresh_live_decision,
test:codex/requests/tests.rs::an_unknown_method_can_collide_with_a_pending_callback,
test:codex/requests/tests.rs::an_edit_is_bound_to_the_exact_patch,
test:codex/requests/tests.rs::no_command_callback_can_expand_access,
test:codex/requests/tests.rs::unsupported_restrictions_deny_the_entire_request,
test:codex/requests/tests.rs::resolution_and_gap_retire_only_outstanding_requests,
test:codex/tests.rs::a_gap_retires_every_decision, test:codex/tests/switch.rs::a_gap_invalidates_both_stages_of_a_check,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::unusable_permission_choices_cancel_the_whole_request,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::settling_a_saved_request_respects_the_other_wait,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unusable_saved_request_is_cancelled_before_the_first_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::saved_choices_wait_for_catch_up_and_room_before_releasing_prompts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_live_loop_settles_a_saved_request_after_a_deferred_adoption,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::replay_can_withdraw_an_unusable_request_before_settlement,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_setting_changes_lets_a_clear_through,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_a_switch_that_does_not_ask_counts_it_as_made,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_permission_request_after_a_gap_never_takes_a_lost_ones_number,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_pending_permission_survives_readoption,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restored_driver_answers_the_request_the_saved_one_held,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::cancelling_answers_pending_requests_and_a_gap_makes_the_turn_cancellable_locally,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_viewer_disconnect,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_pending_permission_survives_a_supervisor_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::an_output_gap_while_no_supervisor_reads_is_recovered,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::pending_permission_requests_have_a_byte_budget,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_exact_fit_pair_survives_adoption,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_largest_session_state_still_fits_a_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_whole_message_right_after_a_gap_is_kept,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_reply_during_startup_fails_the_start,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_answer_to_a_clear_ends_the_clear,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_setup_answer_drops_the_candidate,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_update_during_a_load_only_warns,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_update_mid_turn_keeps_the_waiting_question,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_piece_crossing_the_bound_waits_for_room,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::only_a_heads_notification_envelope_rules_out_lost_output,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_goes_ahead_after_lost_output_takes_a_setting_answer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_retired_switch_to_a_mode_that_does_not_ask_counts_as_made,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_dropped_reply_retires_a_setting_change_and_a_dropped_notification_does_not,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_running_call_shows_its_whole_action,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_pending_request_keeps_the_action_it_was_asked_with,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_new_calls_request_with_paths_alone_starts_its_drawer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_whose_action_cannot_be_shown_whole_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_with_choices_that_cannot_all_be_shown_whole_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_message_with_an_unreadable_field_leaves_no_action_to_approve,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_with_an_unreadable_field_is_cancelled_for_that_reason,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::running_calls_keep_their_actions_within_a_budget,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_restored_without_its_action_takes_only_a_refusal,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_before_its_calls_start_names_the_call_the_start_joins,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_request_past_the_event_bound_reaches_viewers_whole,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_repeating_its_call_adds_nothing_to_the_drawer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_retitling_its_call_still_shows_the_calls_own_title,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_retitling_request_past_the_part_bound_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_a_request_started_keeps_that_requests_title,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_repeated_start_keeps_what_it_leaves_out,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_repeated_start_makes_an_unknown_action_known_only_when_whole,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_agents_start_keeps_the_diff_a_request_brought,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_with_an_empty_title_takes_a_requests_title,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_about_a_call_running_across_adoption_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_call_whose_action_was_not_kept_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_an_adopted_call_under_a_digest_shaped_id_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_adopted_call_never_borrows_the_action_of_a_call_sharing_its_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_call_farhelm_ended_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_call_that_lost_output_ended_stays_refused_after_the_guard,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::after_a_restore_every_ended_call_is_refused_until_it_starts_again,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::restored_calls_sharing_an_id_keep_separate_actions_within_the_budget,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::after_a_gap_only_a_call_started_since_can_be_asked_about,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_agents_answer_to_the_turn_ends_the_lost_output_guard,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_lost_output_guard_outlives_a_turn_ended_here,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_idle_gaps_guard_lasts_until_the_next_answer_or_a_clear,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_gap_that_ends_a_clear_leaves_the_old_conversation_guarded,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_gap_before_a_clear_is_sent_retires_calls_and_drops_the_clear,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_lost_output_guard_survives_a_restore,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::each_kind_of_loss_is_named_in_the_warning,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::after_a_dropped_notification_a_call_needs_its_whole_action_again,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_guard_after_a_dropped_notification_lasts_until_the_turns_answer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_notification_dropped_during_a_load_guards_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_about_a_running_call_the_driver_forgot_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::forgetting_an_ended_call_guards_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_guard_after_a_forgotten_call_lasts_until_the_turns_answer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_replay_with_more_running_calls_than_are_kept_guards_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_unreadable_message_engages_the_lost_tool_guard,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_unreadable_message_leaves_everything_else_alone,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_loss_during_a_dropped_clear_still_guards_the_old_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_loss_while_a_conversation_opens_or_is_set_up_guards_its_first_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_loss_outside_any_conversation_guards_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_request_or_answer_leaves_a_turn_one_interrupt_can_end,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_request_between_turns_is_always_noticed,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_answer_to_a_setting_change_retires_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_answer_during_a_start_fails_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_request_with_its_id_last_or_trailing_data_fails_setup,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_request_with_its_id_last_still_makes_the_turn_uncertain,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::only_a_brace_line_that_opens_like_a_message_is_a_damaged_one,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_damaged_answer_drops_even_an_unsent_clear,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unfinished_last_line_is_no_damaged_message,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_tool_message_without_an_id_shows_one_notice,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_with_an_unreadable_call_id_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::output_that_is_not_json_keeps_requests_working,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_request_about_an_overlong_tool_call_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_seven_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_nine_golden_checkpoints_are_adopted,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_uncertain_turn_counts_as_lost_output,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_uncertain_turn_explains_a_request_without_details_once,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_certain_turn_keeps_its_calls_without_their_saved_actions,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_older_run_that_may_have_lost_output_withholds_approval,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_loss_that_is_not_this_older_runs_ends_no_tool_call,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_adopted_without_its_action_offers_only_a_refusal,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_diff_reduced_to_what_is_drawn_draws_the_same,
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_small_edit_to_a_large_file_reduces_to_the_changed_lines,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::large_tool_events_and_their_request_survive_a_checkpoint_as_shown,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_request_adopted_without_its_action_says_why_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_resumed_runs_request_under_an_earlier_tool_id_shows_only_its_own_action

### R-A6JEC: Launch settings and conversations

**Claude (Farhelm).** Before the readiness shell, require this start's folder trust and verify that the approved
canonical folder still resolves to itself. An existing Claude trust entry makes no difference. The wrapper can change
the folder and `HOME`. In both readiness and the live process check the actual working folder against the approved path
and require `HOME` to name an existing folder before SDK import. Check again before opening the Query.

Require stable releases of Node.js from 20, the Agent SDK from 0.3.354 and Claude Code from 2.1.354. Resolve the global
npm root and installed CLI outside the project in the wrapper's environment. Never use a project package as a fallback.
In home or a folder above it the user's own installations sit below the session's folder, so there only a `node_modules`
in the session's folder or a parent counts as the project's. The supervisor refuses those `node_modules` itself, in the
readiness reply and on adoption. It names home in the readiness request. A wrapper's `HOME` doesn't decide this, since
it can lie inside a project. Without a usable home every folder counts as an ordinary project, as does one that holds
tools but not home, such as `/usr`. Refuse undecodable paths, including symlink targets (R-039HR). Before stopping a
session, require one unambiguous stable version number from the
[documented CLI version flag](https://code.claude.com/docs/en/cli-reference). Ignore the product label. Check the SDK's
initialization version independently when opening the Query. Readiness runs no Query and receives no prompt. Wait for
the shell startup marker before sending the request. Require a complete first reply line within the caller's deadline.
Discard later output without waiting indefinitely for login helpers to close stdout. Count the startup output, marker
and reply together against 64 KiB. Discard stderr. Check the capabilities even on newer versions. On Restart require the
SDK lookup to match both the captured session and the bound folder before opening the Query. Require the helm's expected
launch to match the saved launch and complete readiness before stopping the previous agent. Never start fresh on a
failed lookup.

Readiness doesn't check the sign-in. When Claude reports a failed one, tell the user to run `claude auth login` in a
terminal tab and Restart. Claude reports a rejected API key or endpoint token the same way, so mention those too. On
macOS say that a remote Mac needs this even if Claude works for someone using that Mac directly. Its supervisor runs as
a launchd Background job (R-GGEHB). On macOS 26.6.2 such a job could neither read nor write the login keychain, while
Claude Code 2.1.358 accepted a login stored in `~/.claude/.credentials.json`. Claude
[documents that file](https://code.claude.com/docs/en/authentication) as its fallback when the keychain refuses a write.

Use the Claude Code system preset with `snapshot: false` on both start and resume. Otherwise Claude can reuse a recorded
prompt and ignore a change to Farhelm's instructions. Pass the pointer and any extra instructions together as one append
in launch order (R-ANJE2). Omit the append when instructions are off. Keep Claude's user, project and local settings,
including hooks and servers, subject to managed policy and the exclusions below.

Check the current context's model against the SDK catalog and any explicit selection. Require a resolved ID and support
for any requested effort. Guarded requires both auto support on that model and an accepted switch reporting auto. Only
an authorized YOLO launch requests bypass. Exclude plan and worktree switches, cron, scheduled wakeups, remote triggers,
workflows and push notifications. Require a registered blocking hook to deny Agent calls requesting isolation (worktree
or remote) even when no permission prompt would appear. Block worktree creation through the SDK as well, since an agent
definition can request it independently. Preserve each deadline on adoption (R-CR9TC).

Check the root session ID from the first report, and the folder and resolved model at the first root initialization,
even if it precedes the catalog. Later turns can report a fallback model. Check Guarded mode on every initialization.
Give at most one notice per run for unknown informational events. A child can report a different session. Only a root
reply naming a dispatched input confirms the conversation. If a Guarded root reports a different mode or omits the mode
at initialization, interrupt once even before the first visible turn. Keep an observed bypass latched. A gap could hide
a switch or a reset. On lost output or a conflicting report, stop sending prompts and approvals, withdraw unsent work,
return held prompts for recall and warn that work may continue.

Once setup is ready, tell viewers the model the root last reported, without choices, since this Query takes no live
change. Withdraw it at a reset until the new root reports one. Follow `model_refusal_fallback` and the undocumented
`model_fallback`, which Claude sends when it leaves an overloaded model for the rest of a turn. After that turn only the
context reading and the effort report say that the first model is back. Ignore a fallback whose scope is `local`, which
covers a single subagent or side question. Withdraw it after a failure too, and never give one from adapter version 1
state, which records no report.

Beside that model tell viewers the effort Claude says it uses, without choices, and never the launch's (R-QHC43). Only
adapter version 4 or later reports it, always with the model it belongs to. Take both from the report. An environment
variable, a cap in the settings, the model or a skill can each overrule the launch. Take the level from the root's tool
and Stop hooks, which carry what the model request used, and between turns from the SDK's `getSettings`, which gives the
level of the next message. Read it after startup and at the start and end of every root turn. Between turns also read it
once Claude has applied an edited settings file. A running request keeps its level, so during a turn leave an edit to
the hooks. Until the turn's result a hook's report outranks every read. An answer older than a hook's report, a fallback
or a reset counts for nothing. Ignore a subagent's hooks. These hooks never change, delay or refuse the tool call or the
end of the turn, and nothing here delays the adapter's exit. `getSettings` is not in the SDK's public types, so treat a
missing method, an error, two seconds without an answer and an unusable level as no level. Do the same if
`CLAUDE_CODE_EXTRA_BODY`, from the environment or the settings, has an `output_config`. Claude adds that to the request
without seeing it in its own reports. Withdraw the effort on no level, on another model, at a reset and after a failure.

**Codex (Farhelm).** Begin with `initialize` on the stable API, opting into explicit gateway handling (R-04E0J). Require
an absolute Codex home. Send `initialized`, then `account/gatewayOAuth/read`. Require a provider ID and no error. When
authentication is required the status must be `succeeded`. Otherwise it must be null. A missing, inconsistent or
unsuccessful answer ends setup before any authenticated request. Never attempt login.

Read `configRequirements/read` and then `config/read` with the launch directory and `includeLayers: true`. The effective
provider (`openai` for an explicit null) must agree with the gateway. Bind `thread/start` to that provider and
directory, with `ephemeral: false`. Only its reply can establish a root. Require a usable conversation ID, explicitly
absent parent and a non-ephemeral thread with no subagent origin. Check the directory and provider on both the thread
and the effective settings, and verify permissions (R-3CZP5) before accepting the root. A request to continue a
conversation must never start a fresh thread instead.

For a verified resume (R-KA324) use `thread/resume` with the captured ID and `excludeTurns: true`. Use the same
configuration read, instructions, provider and permission checks as for a start. Require that exact root in the reply.
Only Farhelm's own transcript can carry over. A goal may start a turn before the reply. Track its identity on the
requested thread and defer the launch prompt until that turn ends. Never steer the goal with it. Reject overlapping
turns or an active reply without an identified turn. A failed opening must still try to interrupt an observed goal turn
(R-3CZP5).

When instructions are enabled, append Farhelm's launch block to the effective `config.developer_instructions` from that
read, separated from any existing text by a blank line. An explicit null means no existing text. Omit
`developerInstructions` when instructions are off or the value cannot be established. In particular, opening a writable
thread can enable a disabled project layer (R-ZED3J). Omit the override then unless the directory has an explicit
untrusted choice. Never copy disabled instructions or replace base instructions or project files. A failed read that
also leaves the provider or permissions unknown fails setup. See R-ANJE2 for what Codex itself persists.

After the gateway check, page through `model/list` for this provider. Use the model's wire name. Skip hidden models.
Limit discovery to 16 pages and 128 KiB of retained choices. Warn and discard a partial or unusable list. It supplies
this session's choices and media capabilities only. Never replace the helm's launch catalog with it.

Offer `/model` and `/effort` for the next `turn/start`. Validate effort against the next model. Keep the previous effort
if still offered when changing model, else take the new model's advertised default. A retraction, a steer or an
unsolicited turn leaves choices pending. A successful clear drops them. A rejected start drops the choice it carried,
preserving any newer pick. Choosing the active pair again cancels an unsent change when no switch is awaiting
confirmation. Recheck a newer pick against the active pair when the switch settles. Codex need not report a change to
the same settings.

On attach and live, publish the pending choice on `SessionMeta` with `selection_phase` set to `next_start` for an unsent
pick or `checking` for a sent switch awaiting confirmation. A newer unsent pick wins for both values and phase. Publish
an unverified attempt as a separate display pair. Keep `ConfigOption.current` at `Unknown` even if Codex rerouted this
turn. For any unknown setting, including after an unusable opening report or reroute, if that spelling matches an
advertised or attempted ID, append a numbered suffix until it is distinct so older viewers cannot mistake it for
confirmation. Keep `pending` absent unless a newer pick supplies it. A fresh verified report clears the unverified pair.
When the session ends or fails, withdraw both sent and unsent picks on the live stream and in snapshots.

**Confirming a switch.** Keep the verified pair from before the switch, if known. At the first proof of acceptance of a
local start carrying a switch (reply or echo, R-ACCKR), use a validated root `thread/settings/updated` if one already
answered it. Otherwise issue `thread/read` with that root's `threadId` and `includeTurns: false`. Never check on a
rejection, ordinary prompt, steer, child or autonomous turn. Never poll, load history or resume to check settings.

Checkpoint the read before sending (R-650Q4). Match the numeric request ID, root and local turn number independently of
child and recovery reads. Verify the returned thread's ID, provider and root identity as at opening. Read the wire IDs
in `result.thread.model` and `reasoningEffort`. An explicit null effort completes the pair. A missing field doesn't.
These are conversation defaults. A `model/rerouted` changes only this turn's model and media support.

If the first read was issued before completion, disagrees with the request and exactly matches the verified prior pair,
defer judgment. Read once more at completion, immediately if it already happened. The second answer is final, as is a
first read issued after completion. Allow at most one outstanding read. A validated root settings update can settle the
switch instead at any point, cancelling any read or retry. Ignore duplicate, late and post-clear replies. Always check
permissions on actual settings updates (R-3CZP5).

On acceptance and a match on every requested field, save the whole reported pair once for plain Restart, at the
confirming update or reply's output offset (R-ZRWZT). On a valid mismatch show the reported pair, warn once and keep the
last saved pair. Preserve a newer unsent pick unless it now equals the reported pair. An unsolicited report updates the
display alone. When opening with a settled pair, warn on a fallback and save the pair the opening actually confirmed.

End the turn, clock and reroute normally. Each read has a 60 s deadline. Once the turn has ended and a local start is
waiting, in either order, arm a separate two-second deadline. Neither retraction nor retry extends it. A correlated
answer processed before retirement wins. The first expiry retires the check as unverified (R-CR9TC). If a successor turn
intervenes, even one already known at acceptance, settle an unresolved switch as unverified before handing over. Never
attribute the successor's settings to this switch or undo an earlier confirmation.

An unsupported read, missing evidence, ordinary RPC error, lack of a spare slot (R-PS4ZX) or lost output (R-2G0T3) also
leaves the switch unverified. Keep malformed envelope handling (R-GB1W8). Never resubmit a prompt. For any unverified
switch keep the saved pair, mark both current settings unknown and retain the attempt for display only. Warn once that
the change may have applied and choosing again retries it. Even an effort-only attempt leaves no basis for inferring
media support, dropping a retry as redundant or carrying the old effort into another pick. For an effort-only retry on a
model known before the switch and unchanged by it, send that model explicitly with the effort. Otherwise require a model
pick first.

**ACP.**

The initial prompt is the protocol's first turn, never an argument. Antigravity (Farhelm) gets the Farhelm instructions
through its system-prompt extension unless agent instructions are off (R-035YF, R-2353K).

A launch that names a conversation, a named start (`--conversation`, R-JE2Q9) or a Restart, continues it by
`session/resume` when the agent advertises that, and otherwise, or when the resume fails, by `session/load`.

The exception is a Restart with no conversation content in the carried transcript, as after a reboot. This includes
Restart with… naming a conversation. Count a prompt, reply, thought, tool call or settled permission request or form
from any conversation. Nothing else counts, even a warning about an undelivered prompt or the prompt record itself.
Decide when creating the run, before adding local warnings, and keep the choice through adoption (R-AE47K).

On such a Restart try `session/load` first if offered, even if the agent also offers `session/resume`. If the agent
answers that load with an error and offers resume, discard the partial replay and any calls, requests and settings that
belonged to it, restore the transcript and warnings and try resume once for that same ID. Warn once that Farhelm
couldn't show any earlier messages only if the resume reaches readiness, before dispatching held input. If both fail,
report both errors together instead. Never return to the method tried first. A successful load ends the choice, even if
it returned no conversation content. Only on a Restart with no conversation content to carry, say once when the replay
itself held none.

For any load, take the opening model and effort choices only from the load answer. Discard menus from a failed resume or
the replay itself, including when adopting a run during the load.

An unanswered preferred load can keep a user out of the conversation indefinitely. If it is interrupted, including by
Restart, exit, lost output or an unusable or wrong ID, abandon the attempt. While Farhelm remembers the interruption for
that ID, the next Restart tries resume first if offered, with the usual fallback to load on an error. If resume reaches
readiness, warn once before dispatching held input that the attempt to show earlier messages was interrupted. Forget the
interruption on readiness or an ordinary load answer. Never carry it across a clear or use it to pick the conversation.

When neither is advertised, or the one tried last fails, the conversation cannot be continued. Nor can it when the
answer to either names another conversation. The start fails at once, with no attempt to use the other method. The error
names both conversations. Farhelm sends the other one nothing and never reports it for capture, so an earlier capture
stays and Restart stays offered on it. An answer that omits the conversation ID or gives JSON `null` continues the one
asked for. An explicit non-text value fails the start (below). Neither launch then opens a new conversation in its
place: a named start asks for that conversation (R-JE2Q9), and Restart always preserves it (R-75ND8, R-3XDE5). When
continuation fails, the run ends as a failed start (R-N0Z5E) whose error names the conversation, says why it could not
be continued and that Replace starts the session over (a named start's, also that its initial prompt was not sent, when
it had one). The session list keeps showing that error after the agent's process ends.

A load that ends the run in failure leaves the carried transcript intact. So does one whose replay the agent's exit,
lost output or a Restart interrupts. When restoring the transcript set aside for a load, append the warnings given
during the replay, including warnings about input lost on recovery. If the run ends before readiness, the next Restart
carries the successful replay if there was one, otherwise the transcript the run kept before any replay. Either way it
carries the warnings brought into or given by the run once each. The warnings stay below the newest separator until the
agent is ready in the conversation it was continuing (`CONTRACT/sessions-restart.md`, R-TK73X). When the host is gone,
only the prompts and an interrupted preferred load are accounted for (R-KTME5).

A load's replay takes the carried transcript's place only after the current run's checkout-preparation notices, which
stay while the transcript has room for them (R-20EX4, R-PS4ZX). A permission request still waiting when the load is
sent, one the agent made while a resume that then failed was out, is answered cancelled before it, with a warning: the
agent could not resume the conversation the request was made in, so what it asks about cannot be established. The replay
is the earlier run's history, and the tool calls in it run nowhere now: a permission request the agent makes while it
replays is answered cancelled, with a warning, and once the load finishes the run forgets the replayed calls, reporting
any left running as cancelled. A form (R-FW5K0) is answered cancelled during setup, a resume that then fails included,
and during a load's replay. A later start or permission request under one of their agent IDs names a new call, an update
reaches only a call this run started under that ID (otherwise it is dropped), and none shows a replayed call's command,
paths or diff (R-2G0T3, R-5B6V2). A resume or load that fails may pass on another try, so the session's captured
conversation is untouched and Restart stays offered, as after R-816JY's read failure.

The runtime reports the conversation it opened for capture (R-K32D7) only when the agent's `initialize` advertised
resume or load, so an agent that can continue no conversation is never captured (R-3XDE5). A capture an earlier run made
stays until a run reports another, even when a run's agent advertises neither, so the session keeps its conversation.
While the session's current run is known to advertise neither, Restart is not offered: every Restart of the same launch,
a named one included, runs as a Restart and would fail the same way. The session list shows it unavailable, and a plain
Restart, and a Restart with the same launch, named or not, are refused before anything stops, naming the kept
conversation if there is one. The way back is a Restart with a launch whose agent can continue, naming that
conversation, whose ID the refusal gives (and the failed Restart's error, unless that Restart named another): it
continues the conversation (R-2S4A6, R-RG0ME). Replace starts the session over. A Restart with another launch that names
no conversation resumes the kept capture too, unless an earlier run left a mismatch (R-BPTZ2). That is the helm API's
form, since the app asks for the conversation while the offer is not `resume` (R-0B625). The run's checkpoint saves that
its agent advertised neither, so a starting supervisor knows it again once it adopts the run's host. Until then the
session list offers Restart on the kept capture, though a Restart is refused while the host cannot be read
(`INTERNALS.md`, R-BQ832); once that host is gone, a Restart of the same launch runs and fails again as above.

A conversation clear (R-BWGME) opens a new conversation within the run. Guarded goes first, as at launch; then the model
and effort the cleared conversation had, which may be the user's later picks rather than the launch's, are set where the
new conversation does not already have them, each judged when its turn comes against the settings in the newest of the
new conversation's replies that lists any, never against an update, so an effort whose options the model's change
replaced is set on the new ones; a value is sent although it looks current only while no reply has listed the new
conversation's options, or, for an effort behind a model just sent, until the model's own answer reports them. Until one
has, the old conversation's choices serve only to try the switch. Never show or save their current values as the new
conversation's. A clear saved after its switch follows R-AE47K. A carried value is the choice ID the old conversation
reported. For each setting missing from that conversation's current menu, carry its saved ID if any. Match by ID alone,
never by a choice's label as a launch's selector may be. A launch's own effort waits the same way behind a model it
changes: it is judged when its turn comes, against the configuration the model's answer reports. A launch's own
selectors match by choice ID first, then by label ignoring ASCII case. Effort is sent although it looks current until
that answer reports the options, whatever the agent reports before it; a model or effort not offered when its turn comes
is a warning, leaving the agent's own. An answer to any setting change (a launch's or a clear's setup step, or the
user's own) that reports the option at another value, or omits the option or the value, is a warning saying what the
agent reports, and the session keeps what it reported. A bare success to the user's own permission mode change made with
`session/set_config_option` is a warning too, saying that the agent did not confirm the mode. R-3CZP5 says when such a
switch leaves a possible-bypass warning, and that a `session/set_mode` request saved by an earlier supervisor is
confirmed by any success. For settings other than the permission mode, an answer that lists the option without a current
value but still offers the requested value counts as accepting it. Guarded needs explicit confirmation (R-3CZP5). Except
for the repeated Guarded mode request below, a permission mode change never saves the model and effort or triggers a
fallback for that pair, whatever category the agent gives it. A change superseded by a later pending change of the same
option is not judged. Answers are assumed to come in request order (accepted gap): one answered after a later change can
warn about the later value. The launch's other modes are not set again: the new conversation starts in the agent's own.
The runtime reports the new conversation for capture by the rule above, so Restart continues it, and a run whose agent
can continue no conversation still captures nothing.

While a form waits for the user (R-FW5K0), a mode or setting change is refused and saves nothing (R-HCKBW).

An accepted mid-session `/model` or `/effort` saves the resulting active pair of choice IDs for Restart (R-ZRWZT).
Changing the model can also change the effort. When the new model offers no effort option, save the pair with effort
absent. When the answer gives no options, the changed value and the last report of the other setting are all the session
has to go on. Only explicit `SetConfig` requests for Model or Effort qualify. Opening defaults, other categories,
superseded replies, RPC errors, changes the agent did not take and requests retired on lost output or by a stop
(R-2G0T3, R-HCKBW) save nothing.

When plain Restart carries a saved pair, it replaces both launch selectors. An absent ID leaves that setting to the
agent. After Guarded, match the model and then the deferred effort by exact choice ID alone, as on `/clear`. If either
choice is unavailable, the agent rejects it or the RPC fails, warn in the transcript and leave the agent's setting in
place. On such a fallback at Restart or `/clear`, update an existing pair to what the agent kept once setup finishes
normally, even if neither option remains. On an ACP `/clear` set up before its switch, that pair holds only what the new
conversation's replies said. A reply to a repeated mode request (R-3CZP5) that shows another model or effort than an
earlier reply confirmed is such a fallback, with the same warning. A value none of them gave is absent, and a later
update never changes the pair. A failed Guarded setup, a setup cut short by lost output, broken stdin or a stop
(R-HCKBW), or a dropped clear (R-BWGME) never makes that update. Report a new pair for storage only from a caught-up
runtime in `Phase::Ready`, with no cleared conversation awaiting its checkpoint. The last settled pair remains available
during a clear, after its failure, after the run's host is gone or refused for good, and in a runtime reopened on the
same host until it adopts that host (R-K32D7).

Save the host's output offset at the end of the reply that accepts a switch or finishes setup after a fallback, even
when the pair looks unchanged. A pair carried into a new host starts at zero. A gap can hide an answer already saved in
the database, so catching up or taking another checkpoint must never advance the recovered pair's position.

Every prompt, setting and cancel names the conversation, so its ID must be non-empty, free of control characters and at
most 128 bytes, the size a conversation clear already requires of a new conversation (the capture's bound); the
capture's other checks on the ID do not apply here. An agent that answers `initialize` with a protocol version other
than 1 fails the start before a conversation is opened. The error names both versions, says that no prompt was sent and
says what to do. An earlier capture stays and Restart stays offered on it, since an update of the agent or of Farhelm
can settle it. An agent that names no version is taken to speak version 1. An agent that answers the opening
(`session/new`, `session/resume` or `session/load`) with a non-text ID, a longer ID, an empty one or one holding a
control character, or whose `session/new` answer omits the conversation ID or gives JSON `null`, fails the start
(R-N0Z5E) before anything else is sent. The error gives the cause (for a longer ID, its size and the bound) and says no
prompt was sent, a load's carried transcript stays, and each prompt held while the session started is listed as
undelivered (R-ACCKR). A launch whose own named conversation is longer fails before opening, as one that cannot be
continued. A run saved by a build without this bound, holding a longer ID, stays readable with its transcript: if its
session is open, each prompt it holds is listed as undelivered when it is restored, and a prompt, a stop aimed at a
turn, a mode or a setting is refused afterwards, saying why, while a permission answer, a stop aimed at a permission
request or a pending change (R-HCKBW) and a conversation clear, which do not name the conversation, still work; a clear
is the way on within the run, and Replace starts over. Such a run saved while starting fails at its next setup step. A
run an earlier build saved with an empty or control-character ID is handled the same way.

enforced_by: test:claude-v1.test.mjs::readiness refuses an undecodable tool directory,
test:claude-v1.test.mjs::readiness with ${target} installation or lookup, test:claude-v2.test.mjs::in ${place} only
installed tools run, test:claude-v3.test.mjs::in ${place} only installed tools run, test:claude-v4.test.mjs::in ${place}
only installed tools run, test:claude-v5.test.mjs::in ${place} only installed tools run,
test:claude/compact.rs::the_strip_names_the_model_claude_reports,
test:claude/compact.rs::an_unreliable_model_stays_off_the_strip,
test:claude/compact.rs::the_strip_follows_an_overload_fallback_both_ways,
test:claude/compact.rs::the_strip_follows_every_effort_report,
test:claude/compact.rs::an_effort_reported_during_setup_shows_once_ready,
test:claude/compact.rs::saved_effort_requires_the_adapter_that_reports_it,
test:claude/wire.rs::effort_reports_need_version_four, test:claude-v4.test.mjs::effort follows Claude and not the
launch, test:claude-v4.test.mjs::an edited settings file updates the effort between turns, test:claude-v4.test.mjs::only
the current root reports an effort, test:claude-v4.test.mjs::an effort always names the model it belongs to,
test:claude-v4.test.mjs::the start of a turn never overrules its first hook, test:claude-v4.test.mjs::an extra request
body hides the effort it replaces, test:claude-v4.test.mjs::an edited settings file leaves a running turn alone,
test:claude-v4.test.mjs::a pending effort question never delays the exit, test:claude-v4.test.mjs::a local fallback
leaves the turn's effort alone, test:claude-v4.test.mjs::a new chat starts without the old one's effort,
test:claude-v4.test.mjs::a late answer never replaces a newer effort, test:claude-v4.test.mjs::an effort Claude doesn't
name is reported as unknown, test:claude/probe.rs::readiness_checks_the_bound_conversation,
test:claude-v1.test.mjs::open rechecks the home alias, test:claude-v1.test.mjs::open refuses a replacement at the same
path, test:claude-v1.test.mjs::open stays in the verified folder,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_readiness_binds_the_wrapped_command,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::direct_agents_start_in_the_directory_their_probes_check,
test:claude/mod.rs::adoption_checks_installation_before_load, test:claude/mod.rs::adoption_accepts_tools_below_home,
test:claude/probe.rs::deadline_covers_login_and_reply, test:claude/probe.rs::wrapper_gets_only_the_readiness_request,
test:claude/setup.rs::guarded_needs_both_checks,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:claude/setup.rs::capabilities_belong_to_the_selection, test:claude/setup.rs::resume_checks_the_target_before_open,
test:claude/setup.rs::resume_uses_only_the_current_append, test:claude-v1.test.mjs::fresh Claude Code preset on
${start}, test:claude/setup.rs::incompatible_or_unexpected_replies_stop_setup,
test:claude/mod.rs::mismatched_root_returns_waiters, test:claude/mod.rs::guarded_conflict_interrupts_once,
test:claude/mod.rs::refused_mode_latches_bypass, test:claude/mod.rs::conflict_before_first_turn,
test:claude/mod.rs::core_gap_withdraws_launch_and_preserves_waiter,
test:codex/open.rs::automatic_goal_before_resume_holds_the_launch_prompt,
test:codex/open.rs::bad_resume_interrupts_an_early_goal_without_starting_another_thread,
test:codex/settings.rs::repeated_cursor_discards_partial_choices,
test:codex/settings.rs::only_a_confirmed_switch_replaces_the_saved_pair,
test:codex/settings.rs::either_order_needs_both_reports,
test:runtime/tests/codex.rs::two_switches_without_settings_notifications,
test:runtime/tests/codex.rs::an_ended_legacy_session_withdraws_its_pick,
test:codex/tests/switch.rs::a_stale_read_gets_one_retry_at_completion,
test:codex/tests/switch.rs::the_first_waiting_start_bounds_the_check,
test:codex/tests/switch.rs::an_effort_retry_names_the_model,
test:codex/settings.rs::restart_fallback_and_clear_use_confirmed_settings,
test:codex/tests.rs::only_the_outstanding_gateway_reply_can_unlock_setup,
test:codex/policy.rs::gateway_requires_a_consistent_answer_without_repeating_errors,
test:codex/policy.rs::append_only_to_an_established_effective_value,
test:runtime/tests/codex.rs::codex_refuses_a_failed_gateway_or_an_unguarded_opening,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::failed_continuations_keep_warnings_until_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_resume_keeps_its_warning_without_a_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_the_initial_setup_carries_warnings_after_failure,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::stops_that_name_no_conversation_work_past_the_id_bound,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_load_keeps_warnings_from_the_replay,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reopened_runtime_offers_the_closed_ones_choice_until_it_adopts_the_host,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_plain_restart_uses_a_switch_whose_host_died_before_it_was_saved,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_conversation_id_past_the_bound_fails_the_start_and_names_held_prompts,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restored_conversation_past_the_bound_takes_no_work_and_names_each_held_prompt,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restored_conversation_past_the_bound_refuses_a_cancel_and_takes_a_permission_answer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restored_conversation_past_the_id_bound_names_its_held_prompts_in_the_transcript,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_reapplies_guarded_and_the_model_and_effort_the_conversation_had,
test:acp/tests/clear.rs::a_healthy_clear_always_switches_after_the_last_reply,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_carried_effort_is_chosen_after_the_model_it_depends_on,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clears_effort_is_sent_after_a_model_answer_that_lists_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::bare_user_mode_replies_do_not_guess_other_switches,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_clear_opens_a_fresh_conversation_on_the_running_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::launch_settings_apply_one_at_a_time_before_the_initial_prompt,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_launch_effort_is_chosen_after_its_model,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_accepted_switch_saves_the_resulting_pair,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::guarded_mode_changes_leave_saved_choices_alone,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::saved_choices_keep_the_position_of_the_reply_that_settled_them,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_rejected_choice_updates_the_pair_only_after_setup,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_setting_answer_that_reports_another_value_warns,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_opening_without_a_usable_conversation_fails_the_start,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_unreadable_conversation_id_fails_the_start,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_answer_opening_another_conversation_fails_the_start,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_unreadable_field_hides_no_conversation_a_resume_or_load_names,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_speaking_another_protocol_version_fails_the_start,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_opening_keeps_the_capture_and_records_none,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::no_instructions_means_no_meta,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_named_start_continues_by_resume_or_load_and_fails_when_it_cannot,
test:acp/tests.rs::rejected_cold_load_resumes_once_and_warns_only_at_readiness,
test:acp/tests.rs::rejected_cold_load_and_resume_report_both_errors,
test:acp/tests.rs::interrupted_cold_load_prefers_resume_once_for_the_same_id,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_after_reboot_keeps_the_viewers_model_and_effort,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restart_whose_agent_cannot_continue_opens_no_conversation_and_fails,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restart_whose_resume_and_load_fail_opens_no_conversation_and_fails,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_that_cannot_continue_a_conversation_reports_none_for_capture,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_load_cut_short_gives_the_carried_transcript_back,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_loaded_conversations_calls_lend_nothing_to_the_new_runs_requests,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_failed_resumes_requests_are_withdrawn_at_its_load_and_a_failed_start_reports_no_endings,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_pending_load_saves_the_resume_reason_only_when_there_is_one,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_that_advertises_neither_way_continues_no_conversation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_that_cannot_continue_keeps_its_carried_transcript,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_restarts_error_outlives_its_agents_exit,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_load_cut_short_keeps_the_carried_transcript,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_during_a_load_carries_the_history_set_aside,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_load_keeps_the_runs_own_checkout_notices_ahead_of_its_replay,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_checkout_notice_during_a_load_survives_the_load_failing,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_failed_delete_that_ended_the_host_still_withdraws_restart,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_restart_whose_agent_cannot_continue_fails_and_withdraws_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_continues_none_refusal_names_the_kept_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_initial_prompt_sent_at_opening_starts_its_turn_now

### R-BED4Q: Manual compaction on Codex

Require the public app-server RPC, a live initialize response identifying the responder and platform and a confirmed
root. Never infer support from an older checkpoint. On resume read the current goal. An active or unknown goal can start
work independently, so withhold the action. Recheck the current root, model, unconsumed choices, requests and background
work at admission (R-KYVNC).

Send one thread/compact/start naming that root. The empty result acknowledges dispatch only. Require a new dedicated
turn/started, a contextCompaction item start and completion with the same ID in that turn and its successful
turn/completed. Keep internal turn ownership for Stop and real requests. Never add a prompt or an empty turn marker. A
method refusal withdraws support. A turn can start before the acknowledgment. Require both before declaring success.
Bound the wait for acknowledgment to a minute and the whole operation to thirty minutes. If Codex fails to settle by the
deadline, report uncertainty and end the protocol rather than permit a competing prompt on an unknown turn. Never retry
the action.

Only withdraw a command that is still in the supervisor's hands. Output from before delivery can invalidate a reading
without proving that the host can drop the write. Never attribute a turn known to precede dispatch to the compaction or
interrupt it on the compaction's Stop. A Stop naming that turn still interrupts it (R-HCKBW). The compaction's Stop
remains available once it is positively identified, even after losing the estimate. An interruption after the item
completed can come after replacement. Treat it as uncertain.

Use the host's saved input position and the RPC, operation, item and turn identities to follow the same operation across
supervisor replacement. Replay available evidence before enforcing deadlines. Never submit a second request on adoption.

enforced_by: test:codex/tests/compact.rs::compaction_notifications_can_precede_acceptance,
test:codex/tests/compact.rs::stop_survives_lost_compaction_outcome,
test:codex/tests/compact.rs::recovery_to_idle_releases_compaction_without_inventing_success,
test:codex/tests/compact.rs::recovered_item_authorizes_only_stop,
test:codex/tests/compact.rs::two_compaction_items_do_not_publish_an_estimate,
test:codex/tests/compact.rs::earlier_work_cannot_settle_or_receive_compact_stop,
test:codex/tests/compact.rs::compaction_does_not_hide_the_end_of_an_earlier_turn,
test:codex/tests/compact.rs::a_refusal_beside_an_earlier_turn_ends_only_the_compaction,
test:runtime/tests/codex.rs::a_turn_stop_reaches_only_work_beside_the_compaction,
test:runtime/tests.rs::only_local_compacts_are_withdrawable,
test:codex/tests/compact.rs::compaction_requires_a_live_idle_root,
test:codex/tests/compact.rs::compaction_stop_and_timeout_do_not_retry,
test:codex/tests/compact.rs::compact_refusal_withdraws_live_support,
test:runtime/tests/codex.rs::codex_adopts_compaction_at_each_boundary

### R-GB1W8: Unknown updates and requests

**Codex (Farhelm).** Each line holds one JSON-RPC message. Reject duplicate keys and ambiguous envelopes. Classify
requests before looking up replies. A server request can use the same ID as a client call, and the number `1` and the
string `"1"` name different requests. Answer unsupported requests with method not found under the same typed ID (signed
64-bit integer or string of at most 128 bytes). Only a matching numeric reply can advance a pending call. Ignore late
and repeated replies. Translate errors from the operation, code and structured provider error type (R-R73TB). Never
quote raw messages, error data or settings in diagnostics. Show a root `warning` as a bounded warning in the
conversation, with fixed wording if its text can't be shown safely. Never log raw warning text.

Decline MCP elicitation and return a failed dynamic tool call with empty content. Refuse external token refresh,
attestation and other unsupported methods without trying them. Keep child activity and permissions separate (R-ZE9PQ,
R-2G0T3). Only notifications for the root can change its turn or settings. Fail on a settings update without a usable
thread ID (R-3CZP5). Treat a malformed or oversized message or a journal gap as lost output (R-2G0T3).

Quietly consume status, name and token-usage reports. Accept context only from the ready, confirmed root's active turn
outside gap recovery with an unambiguous effective model. Use the latest call's total and the window in the same report,
both nonnegative signed 64-bit integers with a positive window at least as large as the count. Ignore invalid pairs. For
a valid pair require positive input and nonnegative output counts for that call whose sum equals its total. Otherwise
clear the reading except for the manual estimate below, since a synthetic window fill can report only the increment.
Suppress unchanged readings. Retain the reading across turns until R-3VV6W requires a reset or model attribution becomes
uncertain. Keep a valid reading through supervisor updates when it fits, subject to the usual reset and size limits.

Require explicit matching `threadId` and `turnId` in `thread/tokenUsage/updated`. Except for that manual estimate, never
buffer a report for later confirmation. Use `tokenUsage.last.totalTokens` and `tokenUsage.modelContextWindow` for
display only (R-K9N6P). Check `last.inputTokens` plus `last.outputTokens` without signed 64-bit overflow. Cached input
and reasoning already count toward those two fields. Accept decreases and window changes. Publishing metadata adds no
activity of its own (R-R1Z4Y).

Stage a single recomputed estimate during a matching manual compaction item. Publish it only after that item and its
dedicated root turn succeed. Drop it on any ambiguity. Require verified responder version 0.180.0 or later (SemVer
precedence) for this reading (R-K9N6P). Use a fresh thread's cliVersion or the responder version in initialize for
display only. A resumed thread's creator version does not identify its responder.

Require one report between item start and completion, on the same confirmed root, active turn, effective model and
operation. Require positive signed 64-bit last.totalTokens within the same report's positive signed modelContextWindow
and zero input, cached input, output, reasoning and any cache writes in last. Reject a missing or invalid cumulative
count or one equal to the window. A synthetic increment can be smaller than the window. Never display the cumulative
count. These checks alone cannot establish replacement. Require the full sequence in R-BED4Q. Withhold on overlap,
multiple reports, stale IDs, failed or interrupted work, output loss, a gap, Stop, model change, clear, replacement or
restart. Compare source as well as counts when suppressing repeats.

This excludes a local summary call followed by a recomputation in the same item. It also excludes a recomputation whose
cumulative count still equals the window after a previous overflow. Prefer no reading to a possible synthetic increment.

Consume root `mcpServer/startupStatus/updated` reports of `starting` and `ready` silently. Neither adds activity of its
own (ordinary live lines still count under R-R1Z4Y), adds a work row nor spends the compatibility notice. Forget any
remembered failure for that root, environment and server. Ignore cancellation once the agent has exited, after protocol
failure or for a retired root. One reported while the agent is shutting down, before its exit, can still warn (accepted
gap). Stopping one turn does not shut down a server.

Warn once per failed or unexpectedly cancelled attempt while its key is retained (R-PS4ZX). Key by root, environment and
server, never by a shortened label. Use an ordinary warning with a bounded plain-text server label. For
`reauthenticationRequired` suggest signing in again. Otherwise suggest checking the server's configuration. Never repeat
the raw error. A failed optional server leaves a healthy conversation running.

While awaiting start, resume or the new thread for `/clear`, buffer failures by candidate thread, applying the same
retry and ready rules. Keep these separate from Guarded containment failures. Handle the current root normally during
`/clear`. On commit reset the record of failures shown and publish only the accepted root's remaining failures. Discard
the candidates on refusal. Keep unrelated, child and global warnings and startup reports out of the root transcript.

Give one compatibility notice per run for unknown root updates, including unknown MCP startup states. At that first
notice log the method through supervisor tracing only as a short ASCII protocol identifier, substituting a fixed label
otherwise. Never log parameters, messages, settings, paths, tokens or raw JSON. Replay can repeat the diagnostic. Keep
request refusal, malformed-message handling and permission checks independent of which notifications stay quiet.

**Claude (Farhelm).** Ignore the updates that Farhelm knows and doesn't show: `rate_limit_event`, `tool_use_summary`,
`auth_status`, `prompt_suggestion`, `active_goal`, `autocompact_state` and `command_lifecycle`. Claude sends the last
one around every prompt that has a UUID, although the SDK declares no type for it. Never show a notice for any other
unknown type: the user can't act on it, and a new Claude Code can send one around every prompt. Log only its name (a
short lowercase identifier, otherwise a fixed label), once per name until 64 are recorded. Restoring the driver from a
checkpoint starts that record over, so a name can repeat.

**ACP.**

Ignore `session_info_update` without checking its fields. Take `usage_update` only from a `session/update` with the
exact `sessionId` of a ready conversation, the old one included until an ACP `/clear` switches, outside load replay.
Replace the last reading only for a changed pair of unsigned 64-bit token counts with `size > 0` and `used <= size`,
including decreases to zero. Both updates stay quiet, even for missing or invalid counts. Publishing metadata adds no
activity of its own (R-R1Z4Y). Keep the reading across turns, ordinary settings refreshes and unsuccessful clears.
Forget it on a new run, a conversation switch, a change of active model ID, a model change the user gave up on (R-HCKBW)
or lost output. Recovery uses only that run's recovered metadata and ordered journal tail. A notice already in a
transcript stays.

Output on the protocol stream that is not a protocol message is noticed a few times, quoted except where R-FW5K0 forbids
it, and otherwise skipped, except that a damaged protocol message is handled as an overlong line is, as lost output that
is always noticed unless it counts as a notification (R-2G0T3), and that a damaged notification, another line that
starts as a JSON object but does not parse, or a tool message without a readable call ID, which is noticed once, can
make later permission requests be cancelled (R-2G0T3). A reply naming a request id but carrying neither a result nor an
error (a null result is a result) is such output: it answers nothing, so the request it names stays pending until a real
reply comes, a setup step such as Guarded's mode switch (R-3CZP5) included. A request whose id is too long, or not a
string or number, is dropped with a warning and no reply, which would copy it (R-PS4ZX); a permission request with an
overlong option id or kind is answered cancelled, with a notice.

Before the agent answers `initialize`, a line that doesn't look like a message shows as a startup notice (R-20EX4). A
banner from the agent or its wrapper is ordinary startup output. Start the count again when the agent answers
`initialize`, so those lines never use up the warnings after it. Each reply or thought part that isn't text leaves a dim
notice in its place, every time, so nothing is missing without a mark. Name an image, audio or a resource where known.
Otherwise just say content. Non-text user messages the agent sends back share one neutral dim notice per run, during
replay or outside it. Other unhandled updates share one plain dim notice per run. Log each distinct kind once as a short
sanitized ASCII identifier until the record of 64 kinds fills. After that, log a new kind only if it needs its own first
notice. The text, thoughts, plan, tool messages and unknown updates of an ACP `/clear` candidate leave no notice and
stay out of this record. Log each distinct kind of them, other than tool messages, once per clear, as the same
identifier and within the same limit (R-BWGME).

`elicitation/create` is one more unhandled request on a connection that was not offered forms, and R-FW5K0's on one that
was. `$/cancel_request` is handled on every connection, without a notice or a reply of its own: it takes back the
waiting form it names (R-FW5K0). One that names anything else, a permission request included, changes nothing.

An unhandled request under the ID of one that still waits gets no refusal. It ends the session's protocol (R-FW5K0).

enforced_by: test:claude/mod.rs::unknown_updates_are_only_logged,
test:codex/tests/compact.rs::manual_compaction_publishes_one_verified_estimate,
test:codex/tests/compact.rs::estimates_use_the_live_responder_version,
test:codex/tests/compact.rs::ambiguous_usage_never_supplies_an_estimate,
test:codex/tests/compact.rs::uncertain_compaction_never_publishes_staged_context,
test:codex/tests/compact.rs::output_loss_invalidates_a_staged_compaction,
test:codex/requests/tests.rs::unsupported_callbacks_get_their_own_negative_results,
test:acp/tests.rs::each_non_text_reply_or_thought_leaves_a_notice_in_place,
test:acp/tests.rs::non_text_user_chunks_share_one_notice_across_load_and_live_updates,
test:acp/tests.rs::legacy_content_keys_leave_one_notice_for_unknown_updates,
test:acp/tests.rs::unhandled_log_labels_only_admit_short_identifiers,
test:acp/tests.rs::a_full_diagnostic_list_leaves_room_for_distinct_notices,
test:acp/tests.rs::unknown_update_names_cannot_spend_private_notices,
test:crates/farhelm-supervisor/src/direct_agent/codex/tests.rs::context_reports_the_latest_call_only,
test:codex/tests.rs::mcp_startup_is_quiet_until_a_server_fails,
test:codex/tests.rs::mcp_cancellation_during_a_turn_stop_is_unexpected,
test:codex/open.rs::mcp_failures_follow_only_the_accepted_root,
test:codex/tests.rs::unknown_updates_log_only_the_method_once,
test:codex/tests.rs::ambiguous_gateway_responses_fail_without_echoing_private_data,
test:codex/tests.rs::provider_failures_depend_on_structured_data,
test:runtime/tests.rs::an_unanswered_handshake_expires_after_replay_at_its_original_deadline,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::updates_map_onto_the_stream_and_unknown_ones_show_once,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::context_replaces_the_pair_only_for_valid_changes_in_this_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::context_waits_for_live_usage_after_load_and_configuration,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::context_follows_the_active_model_across_updates_and_replies,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::context_survives_turns_and_failed_clears_but_not_a_gap_or_switch,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_a_model_change_forgets_the_context_reading,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::context_follows_adoption_but_not_restart,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::noise_is_noticed_a_few_times_and_unknown_requests_are_refused,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_request_with_its_id_last_or_trailing_data_fails_setup,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_overlong_request_with_its_id_last_still_makes_the_turn_uncertain,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_damaged_request_between_turns_is_always_noticed,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::requests_with_unbounded_ids_are_refused,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_mode_reply_with_neither_result_nor_error_confirms_nothing_at_startup,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_mode_reply_with_neither_result_nor_error_confirms_nothing_after_a_clear,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_tool_message_without_an_id_shows_one_notice,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::output_that_is_not_json_keeps_requests_working

### R-FW5K0: Forms the agent asks the user to fill in

**Claude (Farhelm).** Only the built-in root `AskUserQuestion` can ask a form. Never offer generic Allow. Claude keys
answers by the full question text. Require one to four distinct questions with nonblank headers and two to four distinct
labeled choices with descriptions each. Reject blank text and apparent credential requests. Compare questions and labels
after trimming but preserve the originals. Require an explicit boolean `multiSelect`. Reject prefilled answers, previews
or other fields. The form blocks input and requires explicit submission. For a single choice accept one option or custom
text. For multiple choices require at least one checked option. Join the exact labels in display order with a comma and
a space. Reject the form if two selections could give the same trimmed answer. Use ordinary question controls (R-YC4WY).
Require the same live root turn and tool link as for an approval (R-2G0T3). Decline unsupported questions with a
warning. Keep pending forms and outstanding answers within the same eight slots as approvals. Pending forms also share
the viewer's 64 KiB form budget. Withdraw a form when the callback ends. If the turn or linked call ends first, withdraw
the form and deny the callback.

Checkpoint the submitted answer with the removal of the form. A later withdrawal cannot change that answer. An Allow
receipt confirms only that the adapter accepted it. Warn if the adapter declines an answer or the exchange ends without
confirmation.

**Codex (Farhelm).** Handle `item/tool/requestUserInput` only for an open, uncancelled root turn. Never enable the
experimental API to solicit forms. Require explicit `isBlocking`. Put blocking forms first. A nonblocking one neither
holds input nor makes the session read Waiting. Never infer an answer from a timeout.

The form might authorize a connector. Require explicit submission with every question answered, no preselection and no
generic Decline or Cancel. Preserve full questions and options including descriptions. Return one answer per question
ID, in a single-element array. Use the exact option label, or, with `isOther`, custom text in place of any option. Free
text must be nonblank. Refuse the whole form as unsupported with a warning for secret fields, apparent credential
requests, duplicate IDs, blank headings or questions, ambiguous choices or anything Farhelm cannot show in full. Don't
quote its contents in the warning. R-2G0T3 governs withdrawal.

**ACP.**

A connection takes forms (ACP's `elicitation/create`) only when its `initialize` offered form mode. The offer is made
once, when the connection opens, and saved with the run, so a running agent keeps what it was told across supervisor
restarts and updates. A connection opened before Farhelm offered forms never takes one. URL mode is never offered.

The first row that fits decides what a request gets:

| The request                                                                                                   | Its answer                | What viewers see |
| ------------------------------------------------------------------------------------------------------------- | ------------------------- | ---------------- |
| Comes under the ID of a form or permission request that still waits                                           | None, see below           | The run's error  |
| Is malformed, or asks for another mode                                                                        | Error -32602              | A warning        |
| Comes during setup, a load, a clear, after a failed start or with no turn open, or is not this conversation's | `cancel`                  | A warning        |
| Comes after the open turn was cancelled                                                                       | `cancel`                  | Nothing          |
| Cannot be shown or checked as meant, asks for a credential, or is past the bounds (R-7KWMV, R-PS4ZX)          | `decline`                 | A warning        |
| Anything else                                                                                                 | The user's, when it comes | The question     |

A member given twice anywhere in the request makes it malformed, since nothing says which one the agent means. So does a
part that is missing or of the wrong type, even in a form that would be declined for another field. The schema's own
`type` and `properties` may be missing, since ACP gives both a default. A list property without `items` could take
anything, so it is unsupported, not malformed.

A supported form asks for at least one field. A field is free text (with length limits and the formats `date`,
`date-time`, `email` and `uri`), true or false, an integer or a number (with inclusive limits), one of a list of
strings, or several of one, each with an optional title, description and default. A keyword Farhelm does not know makes
the form unsupported, because the user could then send what the agent refuses; ACP's `_meta` is ignored. So do limits
nothing can meet, a choice listed twice, a field or choice with no name to show, a default the field's own rules refuse,
and a text default with control, direction-changing or invisible formatting characters, which the user would send
without having seen them—except ordinary line breaks in an unformatted free-text field, which its multi-line box shows
as line breaks. Incoming `\r\n` line breaks in an unformatted default are normalized to `\n` before length limits are
checked; tabs, standalone carriage returns, line and paragraph separators (U+2028, U+2029), all other control or
invisible characters, and line breaks in a formatted field (`date`, `date-time`, `email`, `uri`) still decline the form,
and restored checkpoints refuse any `\r`. The further characters that R-07RYQ spells out, variation selectors among
them, don't make a form unsupported: the app shows such a default spelled out above its text box (R-YC4WY). An
unsupported form is declined whole. Showing part of it would ask the user something the agent did not.

A free text field that is marked as a password, or whose name or short title is what a credential is called, has the
form declined. Only names are judged: a longer sentence that mentions a password is ordinary work. A request for a
secret can be worded past this check, so it does not replace the warning beside the form.

The question reaches viewers with IDs the supervisor made for it, its fields and its choices (R-77XBE). Its own ID is
minted as a tool call's is, so after lost output it can repeat in the case R-5B6V2 accepts. It names the tool call the
agent said it comes from only when that call is running now under an ID this run gave it (R-5B6V2). The answer goes out
once, under the agent's own request ID and in the JSON types and names of its schema. A field the user left alone is
absent from it, which is not the same as an empty text, false or 0, and a default is only a suggestion until the user
submits it.

A waiting question is withdrawn, and its request answered `cancel`, when the turn is cancelled or ends, when the agent
takes the request back (`$/cancel_request`), and when output is lost, with a warning then, since the agent may have
moved on unseen. The agent ending withdraws it without an answer. A response the runtime already took stands: a later
cancel or `$/cancel_request` does not touch it.

An answer finds its request by ID alone. So when the agent makes a second request, whatever it asks and whether or not
the connection was offered forms, under the ID of a form or permission request that still waits, any answer, a refusal
included, could settle the wrong one, such as a command the user has not approved. The run gives up on the protocol
instead: it sends nothing more, passes over what the agent still writes, withdraws what was waiting and reads Error
(R-N0Z5E), its session lost, or failed when it had not opened yet (R-ZE9PQ), as after a closed stdout (R-8SQ2T) but
without the wait for an exit. Its notices don't say the agent ended, since it may still be at work. Accepted gap: a
request waits only until its answer is taken, which can be before the agent has read it. If the agent reuses the ID in
between, the answer under way could settle the new request, and Farhelm does not look for that. Accepted gap: two
permission requests an earlier supervisor already held under one ID stay held when their run is adopted.

What a form says and what the user answers stay out of logs, warnings and errors sent to the agent. A refusal, which
only the viewer that answered sees, repeats at most a limit the form set. A form whose line is not valid JSON stays out
of logs too, so a connection that was offered forms doesn't quote an unreadable line that starts like a message
(R-GB1W8). Accepted gap: such a form gets no answer, since its ID is as unreadable as the rest, and the agent waits
until the turn is stopped. The same goes for a form in lost output, a line dropped for passing 4 MiB included (R-2G0T3).
An answered question is kept in the transcript with its answers.

enforced_by: test:claude/requests.rs::claude_form_keeps_keys_and_labels,
test:claude/requests.rs::claude_multiple_choices_have_one_unambiguous_answer,
test:claude/mod.rs::adoption_preserves_claude_question, test:claude/mod.rs::claude_question_withdrawal,
test:claude/mod.rs::overlapping_questions_at_helper_exit, test:claude/mod.rs::claude_question_admission_limits,
test:runtime/tests.rs::claude_journal_overflow_retires_saved_requests,
test:claude/requests.rs::claude_form_answers_follow_handles,
test:claude/requests.rs::claude_form_receipts_survive_adoption, test:claude/mod.rs::adoption_checks_question_writes,
test:claude/requests.rs::claude_form_rejects_ambiguous_or_incomplete_input,
test:codex/requests/tests.rs::explicit_submit_maps_choices_and_custom_answers,
test:codex/requests/tests.rs::secret_ambiguous_and_oversized_forms_are_refused_whole,
test:codex/tests.rs::only_blocking_forms_pause_input,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_is_shown_in_order_and_answered_in_the_agents_own_names_and_types,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::declining_and_cancelling_answer_once_without_contents,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_bad_answer_is_refused_and_the_form_still_waits,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_restored_driver_answers_the_form_the_saved_one_held,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_names_its_tool_call_only_by_the_streams_own_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::forms_are_refused_on_a_connection_not_offered_them,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_malformed_form_is_an_error_to_the_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_may_leave_out_what_acp_gives_a_default,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::an_unreadable_form_is_not_quoted,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_farhelm_cannot_show_as_meant_is_declined,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::only_plain_text_defaults_take_line_breaks,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::saved_suggestions_must_already_have_normalized_line_breaks,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_suggested_answer_keeps_its_blank_line,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_that_plainly_asks_for_a_credential_is_declined,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::forms_past_the_count_or_the_shared_size_are_declined,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_outside_the_conversations_open_turn_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::stopping_the_turn_cancels_waiting_and_later_forms,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_form_does_not_outlive_its_turn_or_its_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::the_agent_can_take_back_a_form_but_not_an_answer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::lost_output_withdraws_the_waiting_forms,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_request_id_used_twice_at_once_breaks_the_protocol,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_agent_that_reuses_a_waiting_request_id_loses_its_session,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_request_id_reused_in_deferred_output_breaks_the_protocol_when_read,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_request_id_reused_before_the_session_opens_fails_the_start,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_broken_frame_is_refused_without_quoting_it

### R-3CZP5: The YOLO latch and Guarded

Keep actual unrestricted root reports, accepted unrestricted use and possible bypass separate across adoption and clear.
A child report never establishes root access. The legacy latch recovery below applies only to the old evidence, never to
erase these warnings.

**Claude (Farhelm).** Guarded requires SDK auto support for the selected model and a successful switch to auto at launch
and on resume. After a transcript reset, check the new root's model against that selection. Require auto in its initial
report and a fresh successful switch to auto before releasing prompts or accepting approval requests. Preserve the
pending check across supervisor replacement. A refusal, conflicting mode or timeout during this check fails the run. A
late success cannot release the queue. A report of bypass latches YOLO even when Guarded fails.

**Codex (Farhelm).** Keep `experimentalApi` false. Guarded requests `on-request` approvals, `auto_review` and
`workspace-write`. Refuse human review. Never substitute one reviewer for another. Rule out managed permission profiles
in the requirements and named defaults in the effective and project configurations before opening. A legacy sandbox
projection cannot establish a named profile's permissions.

Require the requested approval policy and reviewer, the same provider and working directory and a complete
`workspaceWrite` policy. Require network access off, no writable root beyond the working directory in `writableRoots`,
and both temporary-directory exclusion flags present as booleans. Either exclusion can narrow the default temporary
access. Reject unknown sandbox fields, external sandboxes and unverifiable policies. An explicit YOLO launch instead
requests and requires `never` and unrestricted access, with no reviewer selection.

A live turn override (R-072SE) changes the expected policy only on acceptance of its matching start. Until the reply,
validate root settings against either the previous or requested combination in stream order. After rejection require the
previous combination. After acceptance require the requested one. Check folder, provider and all policy fields
throughout. Preserve unrestricted observations in every order. Neither Stop nor a lost reply confirms an override. Stop
waits for the matching start reply to identify the turn to interrupt. A gap withdraws current permission evidence until
a fresh root report passes the checks. A fresh root must pass launch checks again even after a live change.

Check the opening reply's `sandbox` before releasing any prompt. Repeat the checks on every root
`thread/settings/updated`, using `threadSettings.sandboxPolicy`. Guarded also requires an explicitly null
`activePermissionProfile` there. On an unrestricted report during a Guarded session latch YOLO for the run, including
across adoption. On any loss of confirmation fail the protocol run visibly. Withhold further prompts and grants
(R-650Q4) and send `turn/interrupt` for the active root turn, if any. Report that interruption cannot ensure containment
and that Stop or Replace ends the process. Offer Restart here only for a confirmed root. A successful interrupt does not
restore the session. Before the opening reply names the root, retain failed settings checks by thread across adoption.
Reject an unidentified update or an overflow of this bounded record. Only the root's failures count once identified. An
unrestricted opening reply itself also latches YOLO.

During resume check updates for the requested thread immediately. During a clear keep checking the current root. Apply
early failures for the candidate when the reply identifies it. An unsafe candidate latches YOLO if unrestricted and
fails the clear before the switch (R-BWGME). Losing confirmation for the current root fails the run. After lost output,
neither history nor thread metadata proves current permissions. Require a fresh verified root settings update during
recovery (R-2G0T3). A switch check's `thread/read` supplies no permission evidence either. The stable API does not
promise a notification for every change, so a gap can still end the run at the original recovery deadline.

Keep an unresolved start's request ID across adoption, even after timeout or an ambiguous error. An observed root turn
might belong to a goal. Interrupt newly identified work on the root's start notification or the matching reply, skipping
the candidate and successor IDs already finished or targeted. Only a definitive rejection or matching success settles
the start. The failed session accepts no further work.

**ACP.**

For Antigravity (Farhelm), offer advertised modes in order only while ready and idle with no waiting prompt, permission
request, form or setting change. A native choice cannot disable Skip permissions. Stopping the wait cannot undo the
request. Read permission modes only from the `configOptions` entry with ID `mode`, regardless of its optional category.
Use `session/set_config_option` for both mode and configuration inputs that change it. Ignore deprecated `modes` and
`current_mode_update` silently. Finish any `SetMode` step or request an earlier supervisor saved in a checkpoint
(R-AE47K). For that legacy request only, a successful `session/set_mode` reply confirms the requested mode even with an
empty result.

The opening reply (`session/new`, `session/resume` or `session/load`) establishes the starting mode. A
`config_option_update` during opening can be replayed history, so it neither establishes Guarded nor latches YOLO.
Subsequent configuration updates and `session/set_config_option` replies carrying `configOptions` replace the mode list,
even when the change was to another setting. For a `/clear` candidate only replies do until the switch (below). A list
without the mode option leaves no modes. If a `/clear` opening omits `configOptions` altogether, keep the previous
choices to try a switch. Never carry over the previous conversation's current mode.

As a maintainer-confirmed exception to R-K9N6P, count a listed mode as unrestricted if its ID or name contains `yolo`,
`bypass`, `skip` or `dangerous`, ignoring ASCII case. This rules it out for Guarded even if its ID otherwise qualifies.
The observed YOLO mark is best effort and for display only (R-SGT28, R-9K96Q). If the user requests a switch to such a
mode and the agent answers successfully with just `{}` or with `configOptions` listing `mode` without a current value,
keep a possible bypass warning without recording the requested ID as current. Only a matching current value confirms a
live choice. Keep the earlier inference for legacy requests (R-A6JEC). A replacement `configOptions` list that drops
`mode` gives no such evidence. The prompt strip shows the current mode only while the agent lists it (R-QHC43).

The latch fires whether the agent or the user changed the mode (R-X3YRS). It also fires when lost output left a switch
from before live permission requests unanswered (R-2G0T3), or the user stopped waiting for its answer (R-HCKBW). A live
change left without an answer keeps only the possible-bypass warning (R-2G0T3). The latch holds for the rest of the run,
a switch back included (R-P951M). The checkpoint saves it, and adopting the host again keeps it as saved: after a lost
connection, and in the runtime a refused Restart reopens on a host this supervisor already drove. Only for the legacy
latch, a supervisor restart may clear it, until a new definite sample: the starting supervisor's first adoption of the
host (its startup reload's, or a keyed create retry's recovery of a launch an earlier supervisor left unconfirmed,
R-1PMHJ, or a refused Restart's reconnection to a host this supervisor had not driven, R-BQ832, or launch-directory
recovery's, R-WQRM7) keeps it as saved only when the mode the checkpoint records as current is one of the agent's modes
and unrestricted, and clears it otherwise (that mode asks, or none is recorded that the agent lists, so there is no
definite sample). A reconnect before the host has stored a checkpoint that supervisor took clears it again the same way,
so the cleared latch does not come back. A restart never sets a latch the run did not, since the run latches only on a
switch, never on the mode its agent opened in. After a checkpoint with unreadable metadata, a later switch can latch as
soon as an opening reply, configuration update or setting reply supplies the modes again. A Restart's run starts with no
latch.

Apply Guarded (R-QJB3P) first. For Antigravity (Farhelm), prefer `auto`, then `default`. Only those exact lowercase IDs,
explicitly listed and free of the conflict above, count as asking modes. A missing, null or invalid `currentValue`
leaves the current mode unknown for Guarded, even if the first choice or the requested mode would qualify.

At launch and on `/clear`, a successful `session/set_config_option` reply to Guarded's switch must itself report a
listed asking mode as `currentValue` in its returned `configOptions`. Even if the agent opened in an asking mode, a bare
`{}`, a missing mode option or an unconfirmed asking mode fails setup. After an RPC error, setup can continue only if
the agent is already in a listed asking mode, which on a `/clear` only a reply can show. Output lost before a `/clear`
has switched drops its candidate (R-BWGME), even if an asking mode was confirmed before the loss or the setup step it
waited for had not reached the agent.

If Guarded cannot be established at launch, the run fails before its first turn (R-N0Z5E). The error names the agent's
mode when known and says that a YOLO launch runs it in that mode. The launch sends neither the initial prompt (R-JE2Q9)
nor the model and effort. Refuse every later prompt, permission answer, question response and mode or setting change,
and answer the agent's permission requests and forms cancelled, so nothing the user does reaches the agent. A Restart of
a Guarded session is held to the same rule. The agent's process stays idle with its host and transcript until Stop,
Restart, Replace or Delete ends it, as after any failed start.

Once in an asking mode, losing it during Guarded launch setup fails the run even if the agent switches back before
answering. This applies while Guarded's own switch, the model or the effort is outstanding. A launch resumed from a
checkpoint with setup outstanding and no asking mode recorded fails too. A switch seen during launch setup latches only
once the run is ready. A failed start keeps no latch.

A conversation clear (R-BWGME) of a Guarded launch applies the asking mode to the candidate before anything else is sent
to it. The candidate may open in another mode. The run switches to it only if the newest of its replies that lists
settings shows a listed asking mode as current. Drop the candidate if that cannot be confirmed. Once such a reply
confirmed an asking mode, a later reply to another setting, or a `config_option_update` for the candidate or for no
named conversation, may show a mode that does not count as asking or no usable current mode. That alone drops nothing:
set the last confirmed mode again after the other settings, and switch only if the reply to that lists an asking mode as
current. An update never confirms a candidate. No prompt reaches a dropped candidate, and the run goes on in the old
conversation with that conversation's own mode. A setup step already queued for the agent may still reach it, and its
answer changes nothing.

The latch and the warnings are the run's, and a clear never removes one. A report that repeats the mode already recorded
is no switch and latches nothing. Keep what a candidate reports about unrestricted modes with the candidate, in a
Guarded run or not. At the switch it counts for the run as if the new conversation had just opened and then reported it.
Nothing a dropped candidate reported latches YOLO or leaves an observed or possible-bypass warning, since it never took
a prompt.

A clear that an earlier supervisor saved after its switch has no old conversation to keep (R-AE47K).

enforced_by: test:claude/mod.rs::guarded_reset_waits_for_a_fresh_mode_receipt,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_working_chat_reconnected_on_refusal_keeps_a_local_yolo_latch,
test:codex/open.rs::early_widening_interrupts_only_the_resuming_goal,
test:codex/tests.rs::a_gap_withdraws_permission_evidence_until_the_root_reports,
test:codex/tests.rs::a_staged_restriction_cannot_disappear_on_clear,
test:codex/tests.rs::permission_reports_straddle_acceptance_and_refusal,
test:codex/tests.rs::permission_clear_requires_disclosure_and_checks_the_new_root,
test:codex/tests/switch.rs::model_and_permission_share_only_the_turn_start,
test:runtime/tests.rs::codex_permission_write_requires_the_current_viewer_and_save,
test:codex/tests.rs::history_cannot_confirm_permissions,
test:codex/tests/switch.rs::confirmation_cannot_mask_widened_permissions,
test:codex/policy.rs::guarded_checks_profiles_before_opening_the_thread,
test:codex/policy.rs::guarded_checks_the_entire_sandbox_at_open_and_on_updates,
test:codex/policy.rs::effective_settings_must_still_match_the_launch,
test:codex/tests.rs::settings_before_the_opening_reply_are_checked_against_the_eventual_root,
test:codex/tests.rs::unrestricted_opening_latches_even_when_refused,
test:codex/tests.rs::widening_before_the_turn_id_interrupts_once_in_either_order,
test:codex/tests.rs::a_rejected_start_retires_the_late_interrupt,
test:codex/tests.rs::widening_interrupts_only_the_running_root_and_latches_the_warning,
test:runtime/tests.rs::widening_permissions_loses_the_session_and_interrupts_the_active_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_a_switch_that_does_not_ask_counts_it_as_made,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_names_the_same_clear_throughout_setup,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/clear.rs::a_dropped_clear_keeps_the_old_conversation,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_refused_guarded_clear_keeps_the_old_conversation_and_allows_a_retry,
test:acp/tests/clear.rs::a_healthy_clear_always_switches_after_the_last_reply,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::guarded_requires_an_explicit_asking_mode_in_the_switch_reply,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::both_mode_inputs_latch_on_unrestricted_switches,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::guarded_reads_the_mode_beyond_the_config_menu_bound,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_keeps_the_runs_yolo_latch,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_repeated_report_of_the_mode_a_conversation_opened_in_latches_nothing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/clear.rs::only_a_switch_publishes_the_candidates_unrestricted_modes,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_during_adopted_setup_releases_one_prompt_to_the_old_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_guarded_clear_refuses_an_asking_mode_id_named_as_a_bypass,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::interrupted_legacy_setup_stays_in_the_new_conversation,
test:crates/farhelm-supervisor/src/direct_agent/antigravity.rs::guarded_is_the_auto_mode_and_bypass_modes_latch_yolo,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::switching_to_an_unrestricted_mode_latches_yolo,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_supervisor_restart_can_only_clear_the_yolo_latch,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_retired_switch_to_a_mode_that_does_not_ask_counts_as_made,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_yolo_latch_survives_a_lost_connection_and_a_supervisor_restart_clears_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_guarded_launch_that_cannot_be_guarded_fails_before_its_first_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_guarded_start_losing_its_asking_mode_never_releases_work,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_pending_switch_does_not_excuse_losing_an_asking_mode,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restored_guarded_start_still_needs_an_asking_mode,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_replayed_mode_cannot_guard_a_restart,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_switch_during_startup_latches_only_if_the_run_starts,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_agent_s_yolo_latch_is_the_listing_s_yolo_marker,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_retried_create_clears_the_yolo_latch_only_for_a_host_left_by_an_earlier_supervisor

### R-BWGME: A fresh conversation in the running agent

Refuse a clear while manual compaction is unresolved.

A conversation clear is the viewer's `NewConversation` input (`crates/farhelm-proto/src/direct_agent`). It never removes
a prompt from the queue. A successful fresh transcript carries no old conversation text.

The input is refused, naming what is in the way and how to get past it, while a turn runs, prompts wait, a permission
request or a blocking form (R-FW5K0) is pending, a mode or setting change is unanswered, another clear is under way, or
the session is not ready. What waits for the user goes on waiting. Taking the waiting prompts back and then stopping
gets past all of them on a ready run (R-HCKBW), except a Guarded clear that an earlier supervisor had already switched
(R-AE47K), a turn of a run whose conversation ID is too long to send (R-A6JEC), an agent that does not read or honor the
stop, and a Codex switch check after a turn (R-A6JEC). For that check ask the user to try again shortly without
suggesting Escape. A clear that restores permissions is refused for the same reasons, and also when the agent's list of
modes is too malformed to show what would be restored. The refusal suggests a new session. A later usable list from the
agent also ends it. Permission choices that are merely unavailable don't refuse it, as while background work runs or
once a list of modes is lost. Refusing a clear does not start the two-second limit for a waiting prompt. With no prompt
waiting, the refusal can last until the read's 60-second deadline.

When no such condition holds, the runtime asks the agent for a new conversation (Antigravity (Farhelm): `session/new`)
within the same process and protocol session, applying the launch's instruction policy (R-A6JEC). It never sends the
launch's initial prompt again (R-JE2Q9). The clear itself starts no turn (R-N0Z5E).

**Claude (Farhelm).** Only the explicit action sends the advertised built-in command. Ordinary prompts stay literal.
Keep the same Query. A root `conversation_reset` starts a fresh transcript even if another source triggered it. Match
the command UUID when supplied. A malformed or different UUID cannot confirm the request. Remember an unexpected reset
across adoption and mark the new conversation in every snapshot until the next reset (R-A70GF). Keep the reset's
conversation ID separate from the session ID reported by the next root init. Preserve background tracking and warn about
continuing work. Withdraw the old capture before sending the command and before showing a new transcript (R-K32D7). A
definite refusal keeps the old conversation. On timeout suspend sending and Restart. Honor a late reset. Return waiting
prompts for recall on timeout or reset. On reset retire old decisions without copying their contents into the new
transcript. Mark unread prompts already handed to the host as uncertain. The command result cannot confirm the new
session for Restart. Require a real user turn. An ordinary result alone doesn't rule out a later reset. Count its
sequence number even before init, without treating it as a refusal. After a confirmed turn a subsequent driver failure
leaves the saved conversation available for Restart unless output was lost or a reset retired that conversation. A gap
on a ready query can hide an unsolicited reset. Withdraw Restart across adoption even on a resumed query. A late reset
still replaces the transcript without reopening a failed query.

**Codex (Farhelm).** Count a conversation as named only when its opening reply passes all checks. Until then the current
root, transcript, settings and capture stand. Keep one pending ID from the new `config/read` through `thread/start` with
`sessionStartSource: "clear"`. Apply R-A6JEC with the newly read instructions and current model and effort, falling back
to the saved pair if the active model is unknown or a switch went unverified, even one for effort alone. Omit overrides
on that fallback if there is no saved pair. Require a fresh persistent root distinct from the current or resumed ID and
known workers. Verify its permissions before switching (R-3CZP5). Refuse incoming decisions during the clear. If the old
root starts a turn, keep that conversation.

On refusal, timeout or a stop naming this clear, warn and keep the current root. Ignore late answers. A gap during the
clear fails the run (R-2G0T3). On success increment the conversation count, drop unsubmitted picks and retire the old
root's decision origins and pinned rows. Hold publication, unsubscribe and prompt delivery until both the host
checkpoint and the durable capture withdrawal (R-650Q4, R-K32D7). The new root starts unconfirmed. Never restore the
previous ID on failure to unsubscribe or confirm.

Background work of the old conversation does not refuse `/clear`. The new conversation opens with a warning that names
what goes on running and says that Restart ends it, or Stop where Restart isn't offered. Keep counting those subagents
and commands (R-N0Z5E). Stopping a turn leaves them running.

**All three protocols.**

Until the run switches to the new conversation, the runtime refuses a viewer's prompt by its ID. The app holds messages
typed then and gives them back if the clear ends without a new conversation (R-A70GF). The snapshot counts the
conversations clears have opened in this run, so a viewer can tell whether it is looking at a new one. If setup goes on
after the switch, as on Claude, a viewer's prompt waits for it. Another agent's prompt waits at the host and goes to
whichever conversation the clear leaves, unless the run fails or Claude returns the prompt for recall on timeout or
reset. Restart keeps any prompt the clear still holds as undelivered (`INTERNALS.md`, R-BQ832).

Once the run switches, the transcript starts with no old conversation events or omission marker. Keep the prompt record.
The first checkpoint of the new conversation omits the old conversation's undelivered list. Keep a copy until the host
accepts that checkpoint, then discard it before viewers can reattach. If the host goes away first, Restart still has the
old conversation's list. Losses in the new conversation belong on its own list (R-ACCKR). Report each input missing on
recovery (R-650Q4) as a separate warning in the fresh snapshot. A runtime rebuilt after a lost connection writes those
warnings into the transcript it restored. A clear that was in flight then, whose answer the rebuilt runtime replays or
still awaits, would otherwise start the new conversation without them, and no viewer would learn that a message or a
queued prompt may have been lost. A prompt recovered as undelivered before the clear opens belongs to the old list. The
new conversation keeps its warning, but Up no longer recalls its text. Nothing lost is sent again on their account. The
plan, open tool calls and advertised commands are dropped, every viewer is detached to attach again (R-ZE9PQ), and the
new conversation is the run's: the one prompts go to and the one reported for capture (R-A6JEC). A clear never creates a
saved pair where there was none. It never resets the YOLO latch (R-3CZP5).

**ACP.** The agent's answer to `session/new` names a candidate. A Guarded launch's asking mode, then the model and
effort, are applied to it (R-A6JEC) while the old conversation, with its transcript, settings, capture and undelivered
list, stays the run's. Only replies settle the candidate's settings. Keep its newest settings update beside them and
show it from the switch on. Its updates never reach the old conversation. Leave out its text, thoughts, plan and unknown
updates without using up a notice of the run's, logging each distinct kind once (R-GB1W8). When the last step is
answered the run switches in one step. If Guarded cannot be confirmed (R-3CZP5), drop the candidate. A model or effort
the candidate does not offer or take (R-A6JEC) is a warning in the new conversation, leaving the agent's own. Activity
of the candidate before the switch does not drop it: leave out its tool messages too, which engage the lost-tool-state
guard there (R-2G0T3), and answer its permission requests and forms cancelled, with a warning shown from the switch on.
An update or request that names no conversation counts as the old one's, except as R-3CZP5 and R-2G0T3 say, and is never
kept for the candidate. Bound what is saved for the candidate (R-PS4ZX). Farhelm closes neither the old conversation nor
a dropped one. The saved pair survives `Phase::Clearing` into `Phase::Ready`. Only a fallback followed by normal
completion updates it (R-A6JEC). A permission request that arrives while a clear runs, or names a conversation other
than the run's, is answered cancelled at once with a warning, never shown: the user may be about to leave that
conversation, or may never see the new one.

When the agent refuses, or answers without naming a conversation, with a non-text ID, naming the one it already had, or
naming one Farhelm cannot record as the captured conversation (R-K32D7), a warning says the conversation was not
cleared. Its transcript, settings and captured conversation remain, apart from notices. A stop that names the clear
drops the candidate at any point before the switch, in a Guarded run too. Prompts held by the host go to the old
conversation, with one exception. A prompt restored from an older checkpoint while the clear was opening may have been
intended only for the new conversation. List it as undelivered if the clear is dropped. A late answer is ignored. The
agent may keep a conversation Farhelm never addresses. There is no further viewer replacement for a clear that was
refused or given up.

Output lost before the switch (R-2G0T3) drops the candidate, whether or not the agent had been handed the request the
clear waited for. So does a clear request or setup step lost to a broken stdin (R-650Q4). Neither fails the run. After a
broken stdin nothing can reach the agent any more, so list the prompts held for the clear as undelivered (R-ACCKR).

For a clear that an earlier supervisor saved after its switch, see R-AE47K.

**Publication.** The request is written ahead like a prompt (R-650Q4), and a clear in progress is saved in the
checkpoint (from format 2 on, R-AE47K), so a supervisor that adopts the host mid-clear finishes it.

The switch to the new conversation is published only once the host has accepted a checkpoint holding it, which the step
that switches asks for at once. Before that, a runtime rebuilt from the older checkpoint needs the agent's answer from
the host's journal, which may have trimmed it (agent host R-G7KCV), and would then end the clear in the old conversation
as lost output does. So until then the viewers keep the old conversation and stay attached, a new attach is refused to
retry (R-ZE9PQ), nothing is reported for capture (R-K32D7), and an unnamed Restart is refused as one whose agent moved
to a conversation Farhelm has not recorded yet, to try again shortly (R-BQ832). A rebuild that ends the clear in the old
conversation in that window warns that the conversation was not cleared, as above, and nobody was shown otherwise. On
Codex and Claude any such loss of output also fails the run. A host that ends in that window takes the clear with it. An
attach is told why the host cannot be served. If a capture remains, Restart goes on from the recorded conversation with
no transcript carried (R-BQ832). An explicit Claude (Farhelm) Clear has already withdrawn the capture (R-S249S). Once
the checkpoint is accepted, a rebuilt runtime starts in the new conversation, so later prompts go to it and a Restart
decided after it can continue only that conversation once confirmed. On ACP a Restart that chose its conversation before
the switch may resume the old one. Codex (Farhelm) and Claude (Farhelm) must refuse a stale Restart even if the old
agent has stopped (`CONTRACT/sessions-restart.md`, R-BPTZ2).

enforced_by: test:codex/open.rs::clear_commits_only_a_safe_candidate_and_names_background_work,
test:claude/mod.rs::a_gap_retires_even_a_confirmed_resume, test:claude/mod.rs::failed_clear_keeps_late_root_warnings,
test:claude/mod.rs::a_skipped_result_retires_restart_even_after_failure,
test:claude/mod.rs::refused_clear_restores_a_cold_resume_after_adoption,
test:claude/mod.rs::viewer_prompt_waits_across_clear_and_adoption,
test:claude/mod.rs::clear_refusal_restores_the_confirmed_target, test:claude/mod.rs::late_clear_never_releases_waiters,
test:claude/mod.rs::unexpected_reset_settles_the_old_turn_and_queue,
test:claude/mod.rs::unexpected_reset_retires_callbacks_without_copying_history,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:codex/open.rs::early_candidate_widening_prevents_a_clear,
test:runtime/tests/codex.rs::a_candidate_and_its_first_prompt_survive_both_commit_boundaries,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_second_clear_during_guarded_setup_suggests_escape,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_a_clear_before_it_opens_keeps_the_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_names_the_same_clear_throughout_setup,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_is_refused_unless_the_session_is_idle_and_ready,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_waiting_at_a_refused_clear_still_goes_to_the_agent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_waiting_form_keeps_its_conversation_and_settings,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refused_clear_changes_nothing_and_asks_for_no_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replayed_opening_keeps_each_lost_prompt_warning,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_opens_a_fresh_conversation_without_a_second_startup,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::a_failed_opening_keeps_legacy_prompts_out_of_the_old_conversation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_opening_clears_the_list_only_when_saved,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_keeps_a_prompt_a_clear_still_holds,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_the_agent_does_not_complete_keeps_the_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_reapplies_guarded_and_the_model_and_effort_the_conversation_had,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/clear.rs::a_dropped_clear_keeps_the_old_conversation,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_refused_guarded_clear_keeps_the_old_conversation_and_allows_a_retry,
test:acp/tests/clear.rs::a_healthy_clear_always_switches_after_the_last_reply,
test:runtime/tests.rs::replay_can_finish_an_unpublished_switch,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_agent_ending_while_clearing_is_an_ordinary_end,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_restored_clear_finishes_where_the_saved_one_stood,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_published_clear_survives_a_reconnect_whose_journal_lost_the_answer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_attach_waits_for_the_cleared_conversation_to_be_saved,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_cleared_conversation_lost_with_its_host_lets_restart_go_on,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_that_does_not_happen_keeps_the_transcript_and_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_the_host_discards_ends_in_the_old_conversation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_drops_even_an_unsent_clear,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_drops_an_adopted_clear_even_before_the_write,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_during_adopted_setup_releases_one_prompt_to_the_old_conversation,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_whole_message_right_after_a_gap_is_kept,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clears_setup_is_told_apart_from_other_protocol_messages,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_to_a_conversation_farhelm_cannot_record_keeps_the_old_one,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_carried_setting_matches_choice_ids_only,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_permission_request_from_a_conversation_left_behind_is_cancelled,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_carried_effort_is_chosen_after_the_model_it_depends_on,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::format_two_golden_checkpoints_are_adopted,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_busy_clear_is_refused_and_keeps_the_waiting_prompt,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_clear_opens_a_fresh_conversation_on_the_running_agent,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_clear_after_a_restart_opens_a_fresh_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_request_with_an_unreadable_field_is_cancelled_for_that_reason

### R-ZE9PQ: Serving viewers

Include current compaction support and the latest applicable request ID and state in metadata, on attach and in order
with live changes. Operation changes and viewer refusals stay out of transcript history. Omit context while compacting.
Keep each estimate with its source.

Include bounded permission evidence, eligibility and pending request identity in snapshots. Reissue viewer authority on
attachment. Live changes and refusals stay outside replay. Withhold viewer events and refuse attachment for retry until
a checkpoint holds a live permission change, Compact admission or a user's cancellation of Compact before handoff
(R-650Q4).

The snapshot, prompt record, undelivered list and receiver for live events are taken under one lock, so nothing falls
between them. The record (R-ACCKR) lets the viewer settle each prompt it sent. The record and list follow the snapshot
in one or more `Prompts` messages, through the one marked `last`, before `ReplayComplete` and any live event. Further
`Prompts` messages carry additions to the list in order, so viewers can apply the same bounds and drop the same entries
as the host. `PromptsSaved` (R-650Q4) is live only. Neither belongs in the transcript. The snapshot is taken in the same
hold of the attachments lock that ends the attachment it replaces (R-HCKBW), so input on the old attachment either
reaches the runtime before the snapshot or never reaches it.

**Changes to retained items.** Replies and thoughts use the same item IDs and increasing revisions live and on
reattachment (R-5B6V2). Send a replacement or withdrawal as one change. Take the snapshot from the rewritten transcript
(R-PS4ZX), so even a short suffix that starts inside an item never shows a superseded version. A single item changing
leaves viewers attached.

For Claude, append only to an open text block in the current root stream. Match completed text in opening order within
its message, even across stream stop. Show unmatched answers separately. Never append result text again. Mark
interrupted or incomplete previews and keep the preview when the final text was omitted. Withdraw tracked answers by the
SDK event IDs Claude supersedes or retracts. A fallback alone doesn't identify the affected reply. Distinguish a root
retry, which ends the current preview, from a subagent retry, which leaves it alone. Explain when Claude reports waiting
for a usage limit to reset. Omit the account details.

Keep raw thinking, signatures and encrypted blocks out of the Claude adapter's output, even in partial messages. Only an
identifiable reasoning summary can become a thought. A token estimate alone supplies no text.

Show a root tool from its complete assistant block. A reservation for an earlier permission request (R-5B6V2) cannot
start a row or match a task. A result before the start releases the ID without showing a finish. Only a root result for
that open ID or a matching notification as described below can finish it. Ignore duplicate result envelopes in the
retained window. A launch in the background, a detached request or a staged edit doesn't establish completion. Keep the
call open when the result lacks the flags needed to tell. Refuse a root tool result without a session. Never infer
command status from text. Mark omitted output. Retire open calls when Claude retracts their assistant message, on loss
or on exit (R-MG4R6). For a foreground delegation, show the text of the completed Agent report on its call. Omit the
model-facing trailer and never treat a launch receipt as a report.

For a background command, monitor or delegation, match the receipt's task ID and the notification's tool use ID to the
same open root call in either order. A resumed task can keep the original tool link. Never use its later run, a
membership change or an orphan cleanup to finish that call. Use the notification's observation time when known. Keep
conflicting receipts unlinked. A late notification for the original run can finish the call without changing the resumed
task's status.

For Edit and Write show only the result's own patch or the reported contents of a new file. A staged change is proposed.
Never use a Git diff, the previous file or the requested input as evidence of what changed. Keep whole counts through an
adapter cut (R-BGGMT). Mark a missing preview on a successful single result. A missing patch can mean the comparison
timed out.

For Codex, match root items by turn and item, even between turns or after another turn has started. The prompt record
handles echoes of the user's own submissions (R-ACCKR). Only a matching open item takes a delta. An `agentMessage`
snapshot replaces the preview, including any questions. An unchanged completion with a complete preview adds no text and
leaves its observation time alone. Check moderation before reading the answer or questions. Show an answer only without
moderation metadata, with an explicit unmoderated result and no display directive, or with version 1 `show`. On `hide`,
`block` or an unknown directive, withdraw any preview under its existing ID, discard it and ignore subsequent deltas.
Never put the restricted content in a viewer event or a saved transcript. Ignore later snapshots of the withheld answer
too, including during replay (R-PS4ZX).

Only reasoning summaries become thoughts. Give each summary index its own ID. A full summary replaces its parts,
withdrawing any missing from the new summary. Show at most 64 parts, with a notice for a longer summary. Never include
raw reasoning. Keep a plan item's prose separate from the checklist that `turn/plan/updated` replaces as a whole.

Show commands, file changes, MCP calls, searches and image work as tool calls. Only a single unambiguous
`commandActions` entry can classify a command as a read or search. Keep the working directory alongside the action path
so a relative path has a base. Keep a reported exit code independently of the outcome. A command can outlive its turn. A
completion with no observed start gets a row without either endpoint of a duration. Report terminal interaction without
echoing input. Keep textual tool results, omitting opaque payloads, image bytes, MCP arguments and child messages.

Use the file item's supplied changes, replacing the proposal on `patchUpdated`. A successful completion alone marks the
patch applied. Never invent old and new file contents or repeat the cumulative `turn/diff/updated`. If the changes
cannot be read in full, warn and clear the old proposal.

**Claude children.** Pin only local agents. Keep one key per tracked task and a clock for the current activity interval.
An undated observation stays undated on replay. Show up to three rows with waiting children first, then failures, then
running children, preserving the order of the selected tasks. Count the rest as overflow. Omit completed and paused
children. For a running child, show the latest progress reported for that run after its assignment. A progress
description doesn't replace the assignment. A last tool name says nothing about whether the tool is still running.

A pending approval puts a running child in Waiting until its last request settles. Keep the clock across that wait.
Claude identifies the child but supplies no run ID on a request. Use the run still open when the request arrives, or the
next run if none has started or the last one has reported a terminal outcome. A request from an earlier run stays
addressable but doesn't hide a resumed child's activity.

**Codex children.** Keep their activity outside the transcript. Link a child by a `collabAgentToolCall` spawning it from
the root or a verified parent, or by matching `parentThreadId` and `source.subAgent.thread_spawn.parent_thread_id` under
a known parent. A fork, shared session, send or wait doesn't prove ancestry. Treat early `subAgentActivity` as
provisional. Check one at a time by `thread/read` with `includeTurns: false`. Require the exact requested ID and the
same proof of parentage. Never let a stale read displace a newer live report. Fetch no child history.

Send at most three rows on attachment and on changes, plus overflow, confirmed background count and incomplete coverage
(R-N0Z5E). Select waiting children first, then failures, running children and the rest. Keep the selected rows in their
original order. Omit completed children. Name a child by its task path once verified thread metadata or an activity item
naming that child supplies one, even in a late lookup whose status is stale. The latest path wins. Remove one leading
`/root/` before bounding the name and keep nested names. Ignore a path that is `/root` or has nothing but whitespace
before or after that removal. Until then use the nickname with the role if both fit, the nickname, the role or a stable
number. A nickname or role replaces only the number. Accepted gap: a row adopted from an older build keeps its saved
name until a path arrives. Names establish no identity. Show an assignment only for a single recipient spawned by the
root. Keep the first live observation time across Running and Waiting. Repeated reports, replay and metadata alone
cannot supply a fresh start time.

**Attachment lifetime.**

Detach a viewer if a refusal won't fit its backlog (R-HCKBW) or the viewer falls more than the runtime's backlog behind.
Detach all viewers when the runtime re-adopts its host, the host goes away or becomes unusable for good, or a
`session/load` replay or a conversation clear (R-BWGME) replaces the transcript. Viewers attach again when the host can
still serve. A Restart detaches the viewers before it closes the runtime they watch, so no attachment outlives the run
its snapshot named (R-6A50T). An attach to a session whose agent host has ended, or that no runtime here drives, is
refused as not found, with the way out, like an attach to a missing terminal; one whose host is disconnected,
reconnecting, still being caught up with or unusable is refused as unavailable, with the link's reason. So is one while
the runtime withholds events until a checkpoint holds a cleared conversation (R-BWGME), a change of root confirmation, a
retraction (R-650Q4) or a prompt's return to its sender (R-ACCKR). The snapshot would already show what a reconnect
could still undo. For an unconfirmed Codex root, publication also waits for capture withdrawal (R-K32D7). The agent
exiting ends no attachment. Takeover, pause and stall work as for a terminal's attachment (R-CQ5K5).

When lost output makes the open turn uncertain (R-2G0T3), send `TurnUncertain` live and set `ActiveTurn.uncertain` on
attach (R-6A50T). Mark the warning as `OutputLost` so a snapshot preserves where continuity broke, even for a dropped
oversized possible answer without a gap row. An oversized notification that only warrants an ordinary warning leaves
continuity intact. Like `PhaseChanged` and `QueueUpdated`, `TurnUncertain` never enters the transcript. The driver
remembers uncertainty independently of the gap notice, so even a snapshot too short to show the loss keeps the turn's
original start for identity but supplies no elapsed time. Its finish stays undated however the turn ends.

The prompts waiting in the runtime's queue (R-ACCKR) are snapshot state: a viewer starts from the snapshot's list, with
each prompt's ID, and follows the live queue updates, each of which replaces the whole list. Like a phase change, a
queue update is live only: it never enters the transcript, so no checkpoint, Restart carry or later snapshot holds one.
A retraction reaches viewers as a queue update without itself detaching them.

The pending change with no turn open is snapshot state in the same way: the user's stoppable unanswered ACP mode and
setting changes, or a conversation clear that is still opening or setting up its new conversation, and then whether a
stop can still end it (R-HCKBW). Setting changes are shown under the highest ID among the requests they stand for. An
ACP clear keeps the ID of its `session/new` until the switch, so a stop names the same clear at every step. Those IDs
only grow while the runtime keeps its state. One rebuilt from a checkpoint can use an ID again that the checkpoint did
not hold yet, but input from an attachment made before the rebuild is refused (R-HCKBW), so a stop never reaches a later
change than the one shown. A `PendingChanged` tells each change of it live, after the events of the step that made it. A
change sent during a turn shows once the turn is over. A pending clear says whether the run has switched to the new
conversation. The opening itself reaches viewers only in a fresh snapshot (R-BWGME). If setup continues after that
snapshot, each later setup step reports its own request ID with `named` still true, so a stop aimed at the previous step
cannot give up the new one. A Codex switch check after a turn (R-A6JEC) has no stop target and never counts as a
`PendingChange`.

The questions waiting for the user are snapshot state in the same way. `QuestionRequested` and `QuestionResponseRefused`
are live only and never enter the transcript. `QuestionResolved` does, and is what later snapshots show of a question.

The snapshot carries where the agent's protocol session stands (R-MG4R6's phase): starting until the session opens and
its startup configuration steps finish, ready from then on, failed when the run fails, and lost when a session that
opened loses its protocol stream while the agent still runs (R-8SQ2T's Error) or its agent breaks the protocol by using
one request ID for two waiting requests (R-FW5K0). On ACP a refused or unavailable model or effort gives a warning
without delaying readiness. Claude (Farhelm) refuses unsupported choices (R-A6JEC). A Codex or Claude protocol failure
after opening also means lost (R-3CZP5, R-GB1W8, R-A6JEC). A run whose stdout has already closed before it became ready
never moves to ready (staying starting until exit or the grace period fails it, still derived from checkpoint state so a
re-adopting runtime serves the same phase; an already-ready run keeps its five-second grace, R-8SQ2T). Accepted gap:
while the run is starting, an unterminated last line on stdout goes unread, so an agent whose very last output is a
reply without a newline (an error answering the opening, say) fails its start as one that ended before its session
opened, or, if it keeps running, with the closed-output error (R-8SQ2T), each quoting stderr's excerpt rather than its
own reply, and a Restart that fails so does not name its conversation (R-A6JEC). A conversation clear in progress stays
ready, since the agent is not starting again. An ACP clear can fail the run only if an earlier supervisor saved it after
its switch (R-AE47K). It then reads failed: its viewers hold only the new conversation's transcript, and that
conversation never took a prompt. The agent's exit is an event of its own and changes the phase only of a run whose
session never opened, which then failed. Nothing on stdout comes after it: stdout after the exit, which only a
descendant that kept the pipe or the end of what the agent wrote as it exited can be (agent host R-W8GJX), is passed
over, neither shown, nor answered, nor counted as the agent's activity, so later stdout never pushes the exit out of a
snapshot. A gap after the exit, or after the protocol stream closed or was given up on (R-FW5K0) and the run read Error
for it, shows no output-gap notice, an exception to R-VVYHG: a gap that covers output from before the exit comes before
the exit in the journal, so it is still shown. Stderr after the exit still feeds a failed run's excerpt (R-8SQ2T). Each
change reaches the viewers attached at the time as a live phase change, ahead of the events of the step that made it,
except the move to ready, which comes after them: that step can send a prompt (the launch's initial prompt, or one held
while the agent started), and a viewer gets the turn's start before it reads ready. ACP echoes the prompt before the
turn starts. Codex echoes it only on acceptance (R-6A50T). Every later step's events come after the change. A step that
detaches the viewers (see above) leaves the change to the snapshot they attach again with. It never enters the
transcript, so no checkpoint, Restart or later snapshot holds one; the phase is derived from what a checkpoint already
holds, so a runtime that re-adopts the host serves the same phase.

The snapshot (R-6A50T) must fit the stream's bound (R-7KWMV) with room for recent transcript. While the phase is
starting or failed, the snapshot reserves a bounded prefix within that bound for the current run's checkout-preparation
notices still in the transcript ahead of the newest-suffix transcript. Omit the optional context reading first whenever
including it would displace other data or trigger a fallback, in snapshots and live updates alike. Also omit it from
both and skip usage-only updates if the untrimmed metadata with the largest pair with the longest source tag would
exceed the live event limit. Otherwise a change in the number of digits could cost an attached viewer its commands.

When the state would take more than half the output bound, the commands, configuration choices other than the current
ones, the plan's tail, modes other than the current one, the configuration options' tail and finally subagent rows give
way, in that order. Keep the counts, pending requests and waiting questions. Held prompts never give way. Neither does
the unread list, at most 80 prompts (R-7KWMV). The prompts' record and list travel beside the snapshot (R-ACCKR). What
the host waits for between turns never gives way in a snapshot. A mode the agent lists more than once is kept once at
opening, in configuration updates and replies, and when restoring a run saved by an earlier build, so the current mode
is a single entry.

When `fit_meta` drops non-current choices, keep the exact IDs for pending and unverified selections so the viewer can
still name them. If cutting the tail of `config_options` drops a selection, clear both `selection_phase` and the
unverified display pair with it.

enforced_by: test:runtime/tests.rs::a_changed_wait_is_told_without_a_queue_change,
test:runtime/tests.rs::compact_requires_the_idle_target_and_a_saved_admission,
test:transcript.rs::subagents_give_way_before_pending_decisions,
test:claude/mod.rs::viewer_prompt_waits_across_clear_and_adoption, test:claude/tasks.rs::bounded_task_activity,
test:claude/tasks.rs::progress_belongs_to_one_run, test:claude/mod.rs::waiting_child_preserves_sibling_activity,
test:claude/mod.rs::approval_between_child_runs, test:claude/mod.rs::child_retry_preserves_root_preview,
test:claude/replies.rs::retry_retires_the_partial, test:claude/replies.rs::completions_follow_text_openings,
test:claude/replies.rs::fallback_withdraws_only_named_replies, test:claude-v1.test.mjs::only reply text crosses the
partial message stream, test:claude-v1.test.mjs::completed replies omit thinking, signatures and redacted data,
test:claude/mod.rs::unfinished_reply_precedes_turn_end, test:claude/tools.rs::reused_call_after_adoption,
test:claude/tools.rs::early_request_keeps_the_call_id, test:claude/tools.rs::unstarted_call_has_no_transcript,
test:claude/tools.rs::background_flags_belong_to_the_tool, test:claude/tools.rs::foreground_agent_report,
test:claude/tools.rs::agent_completion_without_text, test:claude/tools.rs::edit_results_keep_their_status_and_counts,
test:claude/tools.rs::unavailable_edit_preview, test:claude-v1.test.mjs::file changes stay with one result and retain
counts across cuts, test:claude/mod.rs::background_receipt_across_adoption,
test:claude/tasks.rs::task_links_are_run_scoped, test:claude/tools.rs::withdraw_open_calls_by_message,
test:claude/tools.rs::ambiguous_results_and_refused_agent, test:claude/mod.rs::root_tool_survives_until_gap_or_exit,
test:transcript.rs::fitting_keeps_selection_ids_until_their_options_are_cut,
test:codex/children.rs::early_activity_requires_ancestry_and_keeps_the_first_clock,
test:codex/children.rs::only_linked_children_compete_for_pins,
test:codex/children.rs::a_task_path_names_a_child_in_either_order,
test:codex/children.rs::only_one_root_prefix_leaves_a_task_path,
test:codex/children.rs::a_task_path_renames_only_the_child_it_identifies,
test:codex/children.rs::a_superseded_lookup_still_names_the_child,
test:codex/tests.rs::an_adopted_child_takes_the_next_task_path,
test:codex/tests.rs::a_metadata_read_never_fetches_child_history,
test:codex/projection/tests.rs::display_restrictions_withdraw_previews_and_suppress_later_text,
test:codex/projection/tests.rs::only_summary_parts_become_thoughts,
test:codex/projection/tests.rs::structured_steps_and_plan_text_are_independent,
test:codex/projection/tests.rs::a_proposal_can_change_and_fail,
test:codex/projection/tests.rs::orphan_commands_keep_exit_code_without_an_invented_span,
test:codex/projection/tests.rs::tool_details_do_not_dump_opaque_results,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unanswered_change_reaches_viewers_through_snapshots_and_live_changes_alone,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_prompt_record_follows_a_full_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_keeps_one_stop_target_until_the_switch,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_change_sent_during_a_turn_is_pending_once_the_turn_is_over,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_viewer_attaches_a_direct_agent_and_drives_it,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_reattach_sees_input_accepted_while_waiting_to_take_over,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_attach_without_a_runtime_or_with_the_wrong_stream_is_refused,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::closing_the_runtime_ends_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_becomes_unusable_ends_its_viewers,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_attach_is_served_only_while_connected,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_host_that_goes_away_ends_its_viewers_and_drops_the_run,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_reaches_viewers_once_a_checkpoint_holds_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_attach_waits_for_a_retraction_to_be_saved,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::queue_updates_and_phase_changes_never_enter_the_transcript,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_transcript_replay_ends_the_viewers_attached_before_it,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::output_after_the_exit_is_passed_over,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_mode_listed_twice_is_kept_once,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_viewer_attached_before_a_load_replay_attaches_again,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_starts_an_empty_transcript_and_stays_idle,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_clear_opens_a_fresh_conversation_on_the_running_agent,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::the_largest_session_state_still_fits_a_snapshot,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::context_must_fit_the_live_event_at_its_largest,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::context_never_costs_a_snapshot_event,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::context_never_replaces_a_larger_command_list_with_a_cut_one,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_starting_or_failed_snapshot_puts_the_runs_startup_notices_ahead,
test:crates/farhelm-supervisor/src/direct_agent/transcript.rs::a_pinned_snapshot_fills_the_event_bound_and_reserves_only_unreached_notices,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::the_phase_reaches_viewers_through_snapshots_and_live_changes_alone,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_loads_replayed_prompts_come_while_starting_and_the_launch_turn_before_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_closed_stdout_after_ready_reads_session_lost,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_opening_cut_off_by_a_closed_stdout_never_reads_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_start_reads_failed,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_stays_ready_even_when_guarded_setup_fails

### R-HCKBW: Viewer input

Accept Compact only for the current known run and conversation under the admission lock. Recheck live support and idle
state (R-KYVNC). Refuse when the agent is starting, busy or uncertain or a prompt, setting, clear, form (even optional)
or permission is outstanding. Never convert the request to a prompt. While compacting refuse sends, steering, Queue,
setting changes, Clear and Compact. Keep real questions and permission requests actionable. Stop targets the
compaction's request ID and has no effect on a later operation.

Apply the same ownership and rebuild checks to the typed permission route. Validate the immutable offer under the prompt
admission lock. Send refusals only to the initiating viewer, correlated by request ID. Generic mode and configuration
writes cannot change live permissions.

The ownership check and the delivery happen under one hold of the attachments lock, so a viewer displaced by a takeover
cannot answer the winner's permission request. Input from an attachment made before the runtime last rebuilt its state
from a checkpoint is refused under that same hold, even when the run is the same, since the viewer acted on what the
earlier state showed. A clear that opens a conversation makes an attachment old in the same way, in the step that
switches to it, even before the checkpoint that allows viewers to see the new conversation (R-BWGME). A stop aimed at a
queued prompt from such an attachment does nothing, silently. Any other stop from one is refused.

For Codex, check every file against the completed uploads of this session (R-MQ6EB). Refuse the whole prompt on a
missing or foreign file. Check the original paths again before handing over a write, even after adoption. Use the
session and state directory the supervisor connected to. Require the upload's exact published path and a regular file
with one link, outside staging. The directory is the record of publication. This assumes other processes of the same
user leave it alone (R-0T985).

At dispatch check the destination model's media capabilities (R-A6JEC). Use `localImage` for supported images and
`localAudio` for WAV only with positive audio support. Without it refuse the message, including any text. For other
files send quoted paths as text and warn that the sandbox can prevent access. A steer uses the current turn's model,
including a reroute. Never infer media support from a pending change to a different model.

A viewer's inputs on one attachment are handled one at a time in arrival order. Events produced at intake reach viewers
in that order, including events held back for a checkpoint (R-650Q4). A steer's `UserPrompt` comes from the later step
in which Codex adds it (R-S4ME6). A refusal at intake causes no event. The refusal, which names the prompt when it was
one, the question and the submission when it was a response to one (`QuestionResponseRefused`), the clear when it was
one (`ClearRefused`), or the compact request ID (`CompactRefused`), and is an `InputRefused` notice otherwise, goes to
that viewer alone on its own path (`crates/farhelm-supervisor/src/service/direct_stream.rs`), never inside one step's
events, but in any order relative to the events of other inputs on that attachment, earlier ones included. When a
refusal finds the backlog full, the viewer is detached with `other`, to attach again and settle from the snapshot and
prompt record (R-1RGP7, R-A70GF).

A stop names what the viewer saw, and does nothing once that is gone: a manual compaction by its request ID, a turn by
its number, a prompt by its ID, one permission request with no turn open, which is refused; or a pending change by the
ID it was shown under, which gives up on unanswered mode and setting changes (R-2G0T3) or on a conversation clear
(R-BWGME). It acts on no other turn, prompt, change or request between turns. Stopping a turn still refuses that turn's
requests and forms (below).

On Codex, stopping the root turn cancels its pending edits, returns empty access grants and refuses its outstanding
forms as unsupported. Refuse further requests for the stopping turn. Leave child requests alone. Stopping a single
request affects only the matching handle. Decline an edit in that case so the agent can continue the turn. Finishing a
turn withdraws only that turn's requests (R-2G0T3).

On ACP, once a cancel has been sent for the open turn, any permission request arriving for it is answered cancelled
immediately; a second stop of the same turn sends no second protocol cancel (Antigravity (Farhelm): `session/cancel`)
and still answers as cancelled any permission request remaining pending (such as from an earlier checkpoint). When a
turn finishes, any leftover pending permission requests are withdrawn. Forms the agent asked (R-FW5K0) go the same way
at a cancel, after it and at the turn's end, but never undo a response already taken.

A stop with nothing to act on is accepted, reaches no agent and raises no warning. One from an attachment made before
the runtime last rebuilt its state is handled as above instead. Except for stops confined to the queue (below), a stop
to an agent that has ended or is not reading its input (R-PS4ZX) is refused like any other input.

The first response to a question that the runtime takes settles it. Any later one, from this viewer or another, or one
to a question that was withdrawn meanwhile, is refused and sends the agent nothing. A response that breaks the
question's own rules is refused too, and the question keeps waiting. While an ACP form waits, a mode or setting change
is refused with that reason (R-A6JEC): the agent could drop the question over it and leave the user answering nobody.

A stop aimed at a prompt the viewer saw only as sent cancels the turn it started or joined if that turn is still open.
On Codex, wait for proof of acceptance before interrupting by prompt ID. A `turn/started` while a start is outstanding
could belong to an unsolicited turn. A refusal never transfers the stop to that turn. When the stop also names the open
turn targeted by an unanswered steer, interrupt that turn immediately, even if the steer later fails. After Codex
rejects an interrupt or its reply times out, another explicit stop can retry it for the same open turn. Keep refusing
steers and cancelling requests in the meantime. The completion determines how the turn ended even when the interrupt was
acknowledged. If the prompt waits, the stop says whether to take it back, cancel the older turn the viewer saw, or do
nothing. The runtime decides and acts in one step. A stop aimed at a queued prompt names it by its ID (R-ACCKR) and
takes it back only if it still waits. It never cancels a turn. If the prompt has left the queue it causes no event,
warning or checkpoint. A steer Codex accepted can't be taken back.

Taking a prompt back removes it from the queue in any phase. Its queue update names the prompt's ID so the viewer that
asked can return it to the editor. Viewers get the update only once a checkpoint holds the removal (R-650Q4). A stop
aimed at the queue, or one aimed at a prompt still waiting that asks for no cancellation, sends the agent nothing. It is
taken even while backpressure or an ended agent refuses other input.

enforced_by: test:codex/tests.rs::an_accepted_steer_cannot_be_taken_back,
test:runtime/tests/codex.rs::a_turn_stop_reaches_only_work_beside_the_compaction,
test:runtime/tests.rs::overdue_compact_never_reaches_handoff,
test:runtime/tests.rs::local_compact_refusal_reassigns_the_following_answer,
test:runtime/tests.rs::withdrawing_unsent_compact_forgets_its_position,
test:runtime/tests.rs::stopped_compact_preserves_only_host_owned_bytes,
test:runtime/tests.rs::unsupported_compact_never_sends_a_prompt,
test:transcript.rs::compacting_hides_context_in_snapshots_and_updates,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_refused_compact_names_its_request_only_to_its_viewer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::permission_authority_ends_with_its_own_viewer,
test:codex/tests.rs::a_root_stop_cancels_its_requests_only, test:codex/tests.rs::stop_waits_for_start_ownership,
test:codex/tests.rs::stop_by_steer_waits_for_its_answer,
test:codex/tests.rs::ctrl_c_stops_the_turn_before_the_steer_answer,
test:codex/tests.rs::a_failed_interrupt_allows_one_explicit_retry,
test:codex/tests.rs::a_late_interrupt_error_cannot_rearm_a_new_turn,
test:codex/tests.rs::a_rejected_start_never_steers_or_stops_a_goal_turn,
test:codex/settings.rs::steer_uses_this_turns_model_even_with_a_choice_waiting,
test:codex/input.rs::unsupported_recording_never_sends_the_preamble_alone,
test:crates/farhelm-supervisor/src/attachments.rs::only_published_uploads_in_the_target_session_are_usable,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_refused_clear_changes_nothing_and_asks_for_no_checkpoint,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_of_an_ended_turn_leaves_the_next_one_running,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_of_a_prompt_ends_the_turn_it_started,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_of_a_waiting_prompt_does_what_the_viewer_asked_for,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::escape_takes_back_a_waiting_send_or_stops_its_own_turn,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_stop_can_bypass_backpressure_only_when_it_cannot_cancel,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_refuses_only_the_permission_request_it_names,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::a_stop_of_a_request_does_nothing_while_a_turn_is_open,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs::giving_up_on_a_change_leaves_a_later_one_alone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_answer_from_a_viewer_that_lost_a_takeover_never_reaches_the_agent,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_refused_input_is_shown_and_a_malformed_one_detaches,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_refused_prompt_is_named_and_other_refused_input_is_a_notice,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::input_over_an_earlier_core_is_refused_and_a_take_back_is_silent,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::input_from_before_a_readoption_is_refused_and_changes_nothing,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_clear_fences_the_old_view_before_its_checkpoint,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_full_refusal_backlog_detaches_for_a_new_snapshot,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_refused_question_response_names_its_form_and_its_attempt,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::declining_and_cancelling_answer_once_without_contents,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_waiting_form_keeps_its_conversation_and_settings,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::stopping_the_turn_cancels_waiting_and_later_forms,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_cancel_with_no_turn_open_does_nothing_and_a_turn_is_cancelled_once,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_permission_request_after_a_cancel_is_answered_cancelled_at_once,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_turn_that_finishes_withdraws_its_leftover_permission_requests,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_second_cancel_answers_a_request_still_pending,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::cancelling_after_a_mid_turn_prompt_ends_the_carried_commands,
test:crates/farhelm/tests/e2e/direct_agents.rs::cancelling_a_turn_ends_the_commands_a_mid_turn_prompt_carried,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_retraction_takes_back_only_a_prompt_still_waiting,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_retraction_works_while_the_session_starts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_is_taken_while_the_agent_is_not_reading_its_input,
test:crates/farhelm/tests/e2e/direct_agents.rs::a_retraction_takes_back_the_newest_prompt_and_a_stale_one_changes_nothing,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_is_taken_while_the_agent_closes_its_output

### R-D4659: Prompts from other agents

Such a prompt is a `PromptDelivery::Direct`. It names no observed turn, so on Codex it waits for a new one. It waits
through a clear even before the run switches to the new conversation (R-BWGME). Manual compaction refuses it before
queueing (R-HCKBW). Otherwise it goes the way a viewer's prompt does: one the agent cannot take yet waits in the
runtime's prompt queue (R-ACCKR), with its bounds, its refusals and its drops, and goes in order as the agent becomes
able to take it unless a viewer takes it back (R-HCKBW). This queue is the one exception to R-E4NJS's "no queue", which
covers prompts typed into a terminal. Delivery holds the session's lifecycle claim (R-5AZYG) and, as R-E4NJS says, has
no receipt store or idempotency key, so a retry is a new prompt.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_queue_behind_the_running_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_prompt_queue_has_a_byte_budget,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_behind_a_turn_is_in_the_snapshot_until_it_is_sent,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_while_starting_is_dropped_with_a_warning_when_the_session_fails,
test:/crates/farhelm/tests/e2e/direct_agents.rs::a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over

### R-S4ME6: Prompts during a turn

**Claude (Farhelm) (Steer, or Wait before adapter version 5).** During a turn hand over the user's default sends at
once, as ordinary SDK messages. Never give one a priority of `now`. Claude Code then interrupts the turn, which aborts
tools and subagents, cuts the reply and withdraws whatever it asked the user. The message joins whichever turn is open
when it arrives, even if the viewer saw an earlier one, since Claude reads it next either way. These wait for a new
turn: an explicit Queue, another agent's prompt (R-ACCKR), and one past the 1024 a turn can count. While a root
permission request or form waits, keep a prompt in the queue, where it can still be taken back, and hand it over once
that is answered.

After handing one over, ask the SDK to move the root's running commands and subagents to the background. Claude reads
messages only between steps, and a long command would otherwise hold it up. Claude Code refuses to move a command in its
first seconds, so ask again when it reports the command as a task, as long as a prompt is unread. Never ask for another
tool, which would either fail or come back without its result, nor for what runs inside a subagent. If asking fails, the
prompt just waits for the tool. Never resend a prompt or give up on it after a time.

List an unread prompt as waiting for the agent's current step, ahead of the queue. Only Claude's own copy of the message
on the root, or a root reply or result naming it, proves that it was read. Publish its row then, before any output that
follows. Keep the turn's number, start time and tools. If the turn ends first, Claude reads the prompt next. Start that
turn in the step that ends the old one, with the oldest unread prompt, and add the others once they are read. This is
also what follows an interrupt, since Claude keeps what it was given. An interrupt of that new turn stops it as any
other. When a hook blocks one of several prompts, show its row with the reason as a warning and leave the turn open.

Until pickup of a turn's own prompt is confirmed report it as handed over and unread, with its time, and never warn
about the wait. Neither a long wait nor an idle notification proves a prompt finished. End a turn as blocked, with the
reason as a warning before its end, only on a success result naming its prompt with `num_turns` 0, no error, no
`terminal_reason` and no local command. Drop Claude's own heading and everything from the first line starting with
`Original prompt:`, join lines and cut the reason after 300 characters. An adapter that doesn't report this ends the
turn normally. Wait for a root result naming its input UUID (R-ACCKR). An interrupt goes out once per turn. Wait for its
receipt too, in either order, and hold further input while Claude reports queued turns. An interrupt request alone
doesn't prove cancellation. Report a failed model call even in a successful result envelope. Leave
`perTaskStopAffordance` unset. Setting it would tell Claude to spare tasks the user has no way to stop individually. A
background command can survive the interrupt either way (R-ATSYP). When Claude starts work on its own, start timing at
the first root reply output. An empty bookkeeping result alone opens no turn.

The session advertises `Wait`, `Split` or `Steer`. A waiting agent takes no prompt until the open turn ends.

**Codex (Steer).** An explicit Queue waits for a new turn, as does a prompt that names no observed turn. Only a default
send naming the open turn can steer. Refuse a stale target or a turn already stopping, finished or known unable to take
steers. Count at most 1024 prompts for one turn, including held and unanswered steers. Never reuse an ID still naming
that turn.

Send one prompt request at a time. A start takes its own turn number and clock. An unsolicited root turn gets both
without a user prompt. Wait for proof that a start was accepted before steering it. Send `turn/steer` with the root ID
and that turn's Codex ID as `expectedTurnId`. An accepted steer stays in the listing until a root `userMessage` with its
`clientId` in that turn adds its `UserPrompt` there (R-ACCKR). It keeps the same number, start time and running tools.
If completion wins the race with the reply, refuse held steers and wait for the outstanding one's fate before publishing
the end. Never turn a refused steer into a start (R-ACCKR).

While a start awaits acceptance, a root notification alone does not identify its turn. If a goal finishes before Codex
accepts the start under another ID, keep the local number, clock, stops and held steers with the start. Use only the
accepted ID's completion and reroute. Do not invent a second historical boundary for the finished goal.

If Codex starts another turn during that wait, keep its identity, start time, reroute and any completion. Publish it
before releasing the queued prompts. A rejected start ends as a failed turn. Preserve a turn Codex started
independently, including when a local upload check refused the write.

A root permission request or blocking form holds a steer for that turn. A child permission request and a nonblocking
form leave steering, Queue and new root turns available outside manual compaction. An outstanding form prevents starting
manual compaction. A form or child request arriving during compaction remains actionable without enabling sends. The
session can read Waiting while the root takes input.

**ACP (Wait or Split).** Whether an agent takes a prompt while a turn is open is its protocol adapter's answer, read
once when the session opens and advertised in the session's metadata, where a conversation clear (R-BWGME) keeps it; the
runtime reads its own decision back from there, so a session restored from a checkpoint written before the flag existed
keeps queueing until its next start or Restart. Such a prompt is checkpointed before it is sent, like any other
(R-650Q4). The open turn ends as superseded (`superseded`, with no `finished_at_ms`) in the step that sends the prompt,
right before the prompt's `UserPrompt` and its turn's `TurnStarted`, so the session goes from Running to Running with no
Idle between (R-N0Z5E) and sounds no turn-finished cue. The open turn's running tool calls are not reported cancelled:
the agent keeps the commands it left running, and their end arrives under the new turn. The agent's later answer to the
ended turn's prompt can show that it read a prompt (R-ACCKR). It never ends the new turn. Prompts held until then split
the turn once, together. Only an agent's own command goes by itself, and what is behind it waits for its turn to end
(R-ACCKR). Report each prompt that split a turn as sent, without a way to confirm, until R-ACCKR's evidence of a read.

Delivery of held prompts below excludes any taken back by a viewer (R-HCKBW). Nothing goes mid-turn while a permission
request or a form (R-FW5K0) is pending, since the user answers it first and nobody has checked what an agent does with a
prompt during one, and since ending the turn would withdraw the form unanswered; held prompts go as soon as nothing
asked of the user is pending (answered, taken back by the agent, cancelled by a stop (R-HCKBW), or withdrawn by an
output gap or the turn's end). Once the session is ready, a request the agent makes with no turn open holds prompts the
same way until it is answered (`CONTRACT/harness-antigravity.md`, R-7SXR6). Nothing goes after a cancel was sent on the
turn either: the turn must end as cancelled when the agent says so, not as superseded under a newer prompt; held prompts
go when it has. An uncertain turn (R-2G0T3) takes a prompt like any other: ending it locally is what a cancel already
does to one, and either way its late answer can count only as evidence of a read (R-ACCKR). Prompts that arrive while
the session starts are held and go with the initial prompt, or without one as soon as the session is ready. A viewer's
prompt is refused until a clear switches to its new conversation (R-BWGME). If setup goes on after the switch, a later
one waits for it. Another agent's waits and goes to whichever conversation the clear leaves (R-BWGME).

Whether a request is pending is decided on what the runtime has read when it takes the prompt. The agent may ask in the
moment before the prompt reaches it (the request is on its way, or arrives while the prompt waits for its checkpoint to
be accepted, R-650Q4); the prompt then reaches the agent with the request open, and the request stays shown until the
user answers it, or until it is withdrawn (its turn ended, R-HCKBW). A viewer can take back any of these prompts while
still queued (R-HCKBW). The runtime never reorders or takes back a prompt already taken for delivery to the agent
(R-PXT0D).

enforced_by: test:claude/queue/tests.rs::messages_during_a_command_join_its_turn,
test:claude/queue/tests.rs::a_command_that_just_started_moves_as_soon_as_it_can,
test:claude/queue/tests.rs::after_an_interrupt_claude_goes_on_with_what_it_has,
test:claude/queue/tests.rs::a_hook_blocks_one_message_of_a_turn,
test:claude/queue/tests.rs::what_needs_its_own_turn_waits_without_blocking_the_rest,
test:claude/queue/tests.rs::a_message_waits_here_while_claude_asks,
test:claude/queue/tests.rs::a_message_claude_missed_opens_the_next_turn,
test:claude/queue/tests.rs::a_message_after_escape_opens_the_next_turn,
test:claude/queue/tests.rs::an_older_adapter_keeps_messages_until_the_turn_ends,
test:claude/queue/tests.rs::only_claudes_own_commands_and_subagents_move,
test:claude/queue/tests.rs::a_lost_message_leaves_the_turn_alone, test:claude-v5.test.mjs::messages sent back to back
arrive in order, test:claude-v5.test.mjs::tools move only once the message is through, test:claude-v5.test.mjs::compact
refuses while a message is on its way, test:claude-v5.test.mjs::a repeated message says that Claude read it,
test:claude-v5.test.mjs::a block during a turn names its message, test:claude/mod.rs::a_slow_pickup_stays_a_quiet_wait,
test:claude/turns.rs::a_blocked_prompt_says_why_inside_its_turn,
test:claude/turns.rs::only_the_open_prompts_own_block_ends_a_turn_as_blocked,
test:claude/blocked.rs::the_line_has_only_the_hooks_words, test:claude/blocked.rs::a_long_reason_is_cut_at_a_word,
test:claude/blocked.rs::only_the_documented_shape_is_a_block, test:claude-v3.test.mjs::only a blocked prompt's message
is forwarded, test:runtime/tests.rs::a_prompt_sent_into_an_open_turn_is_listed_until_it_is_read,
test:runtime/tests.rs::a_steer_left_unread_is_uncertain_before_the_turn_ends,
test:runtime/tests.rs::a_loss_follows_what_the_step_settled_before_it,
test:claude/mod.rs::guarded_reset_waits_for_a_fresh_mode_receipt, test:claude/turns.rs::late_receipt_after_silence,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:claude/turns.rs::interrupt_and_result_in_either_order, test:claude/turns.rs::autonomous_turn_has_its_own_clock,
test:codex/tests.rs::a_child_wait_never_holds_the_root, test:codex/tests.rs::one_prompt_has_one_fate,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_during_a_turn_ends_it_and_goes_at_once_to_an_agent_that_takes_one,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::an_agent_cannot_report_supersession,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_wait_while_a_permission_is_pending_or_a_cancel_was_sent,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_waits_for_a_permission_request_made_between_turns,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::prompts_wait_behind_a_form_and_follow_its_answer,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs::a_held_prompt_waits_for_everything_asked_of_the_user,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_retraction_reaches_viewers_once_a_checkpoint_holds_it,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_gap_releases_held_prompts_and_an_uncertain_turn_takes_one,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_held_while_the_session_starts_go_with_the_initial_prompt,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_session_restored_from_before_the_flag_keeps_queueing,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_clear_keeps_prompts_going_mid_turn_in_the_new_conversation,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::carried_commands_keep_their_own_identity_beside_a_colliding_id,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_full_call_list_forgets_the_oldest_ended_call_before_any_running_one,
test:/crates/farhelm/tests/e2e/direct_agents.rs::a_prompt_during_a_turn_goes_at_once_and_the_turns_commands_carry_over

### R-KJKNC: Manual compaction and context on Claude

Keep driving version 1 with its original protocol and no manual action. Use the running adapter's version throughout
adoption (R-A2BX8). Require format 17 or later for version 2 and its context state, format 18 or later for version 3,
format 19 or later for version 4 and format 22 or later for version 5. Preserve the input UUID, operation, position,
absolute deadlines and evidence across adoption. Never start a second Query or repeat a command or read to recover the
result.

From version 2 on require a confirmed or resumed conversation, live summary support and a unique built-in compact at
initialization and after command updates. Recheck before dispatch. Only the explicit action (R-ACCKR) supplies the fixed
command with a new input UUID on the current root. Keep Clear independent. Refuse a command if the adapter has seen
newer root reply output than the supervisor. Process autonomous replies normally up to the adapter’s matching handoff
marker, including through adoption. Require one manual compact_boundary after dispatch and a matching successful
local_command result with is_error false and the submitted input identity. Advance the result sequence even without an
assistant turn. The boundary has its own UUID. A child, replay, automatic boundary, partial result or background event
cannot prove success. Never expose a summary as a new prompt or invent a turn. Stop names the targeted command's SDK
input UUID. If the adapter has already seen the command end or cannot attribute the work to it, report a missed
interrupt without interrupting the Query. Bound the interrupt receipt separately. A missed Stop leaves the command its
full thirty minutes. If Claude aborts after the boundary, report uncertainty. When Claude says why a compaction failed,
add a notice with that reason. On loss or unresolved completion report uncertainty. Preserve the restriction on Restart
after loss of output from a ready Query.

Reuse the startup summary. After manual success and ordinary successful root results ask that Query for getContextUsage
with summary detail only. Require a model and valid totalTokens and rawMaxTokens from that answer. Its model is the
session's from then on (R-A6JEC). If a failed or stopped turn ended on another model than the session opened with, ask
then too, to learn which one is in use. Never substitute a rounded percentage, boundary tokens, quota or category
request. Mark the pair as an estimate against Claude's effective context window (R-3VV6W). Serialize reads without
delaying approvals, prompts or other SDK callbacks. Bound the wait after a result to five seconds. A missing, failed or
late sample loses only the reading. Ignore superseded answers after another turn, model change, clear, replacement or
restart. Keep operation and version evidence when trimming optional readings.

enforced_by: test:claude/compact.rs::autonomous_reply_supersedes_only_the_compact_reading,
test:claude-v2.test.mjs::compact refuses unseen replies without blocking later choices,
test:claude/compact.rs::a_compact_refusal_cannot_release_a_prompt_mid_reply,
test:claude/compact.rs::compact_uses_the_observed_reply_sequence_after_adoption,
test:runtime/tests/claude.rs::autonomous_reply_overtakes_compact_handoff,
test:claude/compact.rs::adoption_preserves_the_compact_interrupt_target, test:claude-v2.test.mjs::late compact
interrupts never reach another turn, test:claude-v2.test.mjs::compact interrupts require the active SDK input ID,
test:claude/compact.rs::autonomous_root_turns_refresh_or_retire_the_previous_sample,
test:claude/compact.rs::ambiguous_compact_output_warns_once_across_adoption,
test:claude/compact.rs::missed_compact_interrupt_preserves_the_command_deadline,
test:claude/compact.rs::a_stop_after_the_result_adds_no_warning,
test:claude/compact.rs::a_failed_compaction_names_the_reason_claude_gave,
test:claude/compact.rs::compact_stop_reconciles_replacement_before_and_after_receipt,
test:crates/farhelm-supervisor/src/pi_extension.rs::claude_adapter_keeps_other_versions_and_refuses_collisions,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::claude_readiness_binds_the_wrapped_command,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::isolated_claude_driver,
test:claude/compact.rs::compact_summary_and_literal_followup, test:claude/compact.rs::compact_without_a_current_summary,
test:claude/compact.rs::compact_rejects_unrelated_evidence,
test:claude/compact.rs::compact_checks_live_support_and_refusal, test:claude/compact.rs::compact_stop_and_gap,
test:claude/compact.rs::compact_checkpoint_rejects_version_and_identity_skew,
test:claude/compact.rs::compact_requires_a_single_boundary_after_dispatch,
test:claude/compact.rs::reset_invalidates_the_pending_compact_summary,
test:claude/wire.rs::compact_commands_and_replies_need_version_two,
test:runtime/tests/claude.rs::adoption_preserves_the_assigned_compact,
test:runtime/tests/claude.rs::claude_adopts_compact_without_repeating_the_command_or_summary,
test:claude-v2.test.mjs::manual compact uses one Query and summary detail, test:claude-v2.test.mjs::compact requires a
unique live built-in, test:claude-v2.test.mjs::early removal wins over initialization,
test:claude-v2.test.mjs::unsupported summary never falls back to full, test:claude-v2.test.mjs::a hung summary cannot
block prompts or approvals, test:claude-v2.test.mjs::a rejected read loses only its own sample

### R-ACCKR: The prompt queue

During manual compaction keep editing available but refuse desktop sends, steering and Queue before submission. Explain
the wait and retain drafts, files and recordings. The command itself never enters the queue or prompt record.

A prompt the agent cannot take yet, a viewer's (R-HCKBW) or another agent's (R-D4659), waits in the runtime's one queue:
one sent while the session starts, while a conversation clear runs (a viewer's only once the run has switched, R-BWGME),
while a root permission request waits on the user, with or without a turn open (R-S4ME6,
`CONTRACT/harness-antigravity.md`, R-7SXR6), while a blocking form does (R-FW5K0), during a turn the agent cannot take a
prompt in, or behind earlier prompts for the same destination. List them in arrival order. During a Codex turn only a
steer for that turn can go, even past an earlier Queue. Count intent and target in the size of the saved prompt
(R-S4ME6). The queue holds up to 16 prompts and 128 KiB, so a snapshot always lists it whole (R-6A50T) within the
stream's bound (R-7KWMV); a prompt past either is refused with the reason, and so is one to a run that failed. A steer
counts toward both from intake until Codex adds it to the conversation, even when it goes out at once. So does a prompt
handed to Claude during a turn, until Claude reads it. The queue is saved in every checkpoint, so it outlives viewers,
the desktop app and the supervisor (R-AE47K).

**Prompts that waited go together.** When a turn can start, give the agent everything waiting for one in a single
message, oldest first, so it reads all of it before acting on any. This covers the launch's first prompt with whatever
arrived during startup, and prompts held for a clear. They share one turn, with one start, clock, reply and end. Each
keeps its own ID, row, files and place under Up, and counts as read, refused or lost by itself. Separate their texts
with a blank line. A stop naming any of them stops the turn. Save with each message in the write-ahead record which
prompts it carries (R-AE47K). A prompt the agent can't take, such as a recording for a model without audio, comes back
alone and holds up no other. Once a message to Codex is saved for sending, a file missing at the handoff returns every
prompt in it (R-HCKBW). A steer goes by itself. Prompts for Claude's open turn that waited for the user's answer go
together once it arrives.

Two things part a group. Claude learns who wrote a message from a flag on the whole of it, so send the leading prompts
of one sender and leave the rest for the next turn. An ACP agent recognizes a command only at the start of a message and
takes what follows as its argument, so send a prompt starting with an advertised command by itself. Until the agent has
listed its commands, do the same for any prompt whose first word starts with `/`. The prompts behind a command go when
its turn ends, even to an agent that takes prompts mid-turn. A new message from a viewer sends the next of them at once.
So does lost output, since it may have contained that end (R-2G0T3).

The app sends the prompts it held for a clear as one group, every one but the last marked as having another behind it
(`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-MG4R6). Keep those at the attachment until the last arrives.
Then take all of them in one step, judging each by itself, and release what the agent can take. A group has at most 16
prompts. End the attachment on a larger one or one cut short by another request. If the attachment ends first, its
incomplete group was never accepted.

While a Codex switch check remains unresolved (R-A6JEC), hold new starts both at intake and on dequeue. Leave steers for
an open turn alone. On settlement by reply, notification or expiry, explicitly release eligible prompts even on a silent
stream. Process any deferred stop first, honor other holds and recheck attachments (R-HCKBW).

The runtime records prompts by their own IDs (R-QEZRK). Refuse a send whose ID is still in the record or undelivered
list, including a list kept until a clear is saved. The record has an ID of its own and counts all prompts accepted. In
acceptance order it keeps every open prompt and the 64 settled ones accepted most recently, even when an older prompt
settles last. It tracks whether an accepted checkpoint holds the prompt. A prompt is open while waiting (including a
launch's first prompt before it goes out), or sent (in the write-ahead record or written) without evidence of a read.
With 64 or more sent and unread, refuse a new prompt saying the agent is not reading. A prompt taken back is settled.
When a run ends, fails or loses its session, an open prompt never handed over is undelivered, and one handed over is
uncertain. A prompt the host discards is undelivered even on a continuing run.

For Claude (Farhelm), echo every prompt of the message before starting the turn. A stream event, assistant message or
result on the current root proves pickup only for the input UUIDs it names. One result can cover several prompts or
none. For a prompt handed over during a turn, so does Claude's own copy of it, which adapter version 5 forwards
(R-S4ME6). If the run ends before that, it is uncertain. An echo, a write or child activity proves nothing. Check the
sequence of results across the whole process, including results without input IDs. A gap means lost output.

The helm identifies who submitted the launch, including when a template supplied the text. Approving an agent's request
leaves the agent as the sender. Carry that fact with the prompt through checkout recovery, the queue, write-ahead
record, echo and undelivered list. Label the echo “Agent prompt”. Recall keeps the source with the text, including edits
and a switch between sessions. When adjacent identical entries collapse, keep the newest one's source. A fresh draft
starts as human. Send both kinds of prompt literally with `client_composed: true`. Only a separate manual compact action
may send the fixed built-in /compact without that flag. Never convert a submitted prompt into this action. Set
`isSynthetic: true` and omit `origin` for agent input. Only human input gets `origin: { kind: "human" }`.

For Codex, a successful start reply or the root user message echoing the supervisor's `clientUserMessageId` proves a
read. A steer needs a root `userMessage` with its exact `clientId` in the expected turn, live or during recovery
(R-2G0T3), before or after its reply. An accepted reply alone proves only that Codex holds it. A write alone leaves
either submission sent and open. No longer retractable, it can still be refused. An accepted steer can't be. Keep it in
the listing until that item arrives, marked as waiting for the agent's current step. If its turn or the run ends first,
list it as uncertain, also on a continuing run. Preserve its text and files even before it has a row. Losing the answer
after handoff leaves delivery uncertain unless there is proof of a read.

A conclusive protocol rejection means the message did not arrive, even after a write. The same goes for a held steer
whose turn ended. Settle either as `Refused` if the sending attachment is still present. Wait for a checkpoint holding
that outcome before returning the prompt by ID on that attachment's refusal channel. A disconnect after settlement
leaves the saved record to tell the sender. If the attachment was already gone, including after takeover or adoption,
settle as `Undelivered` instead and list the message. Never return it to a different viewer's editor.

For ACP an answer to the prompt's own request counts, whatever the result. Once the host reports the write, an answer to
the request of the turn the prompt split counts too. Ending that turn locally proves nothing, and keeping its request
for this purpose never holds up `/clear`. A read covers every earlier prompt on the same input stream. Naming a new
conversation for a clear covers the prompts written before that request.

On ACP, work on a prompt in this conversation (a message, thought, tool call or update, plan, permission request or
form) counts after the host reports the write only if no earlier request was unanswered or command still running then.
News about settings, modes, commands or usage proves nothing. For a write first learned of at adoption, only an answer
to the prompt's own request counts directly in the replayed tail, since the other output might predate the write.
Accepted gap: even live, output the agent had already produced when the prompt was written can count as a read.

Every prompt keeps one ID for its whole life (R-QEZRK), including across checkpoints. A waiting prompt from an older
checkpoint that supplied no ID or repeated one gets an ID derived from the run and its place, the same at every
adoption. The record keeps this ID even when the prompt moves up the queue. The listing gives the size of the saved
entry, which can still have the old ID or none at all, so an upgrade never puts a full queue over its byte limit.

Every change to the queue (a prompt joining it, leaving it for the agent, taken back, or dropped), a steer's acceptance
and read, and any other change in the wait the listing gives a prompt (R-6A50T), is one queue update listing the whole
queue, emitted in the step that made the change. A prompt leaving for the agent has its update ahead of any `UserPrompt`
for it. On ACP that row starts a turn immediately, after the rows of every other prompt in the same message. Codex
starts the turn first, echoes the prompts of a start once accepted and a steer once read (R-6A50T). A prompt that joins
Claude's turn gets its row once read too. The update is live only (R-ZE9PQ). A removal at the user's request reaches
viewers only once a checkpoint holds it (R-650Q4).

When the run ends or Restart closes it, list every undelivered or uncertain prompt, including the launch's first prompt
and any a clear still holds. Never list a prompt the user took back. This applies on a failed start, a clear's Guarded
setup failing the run (R-3CZP5, R-AE47K), an exit, stdout closing, a lost session or a start whose input broke
(R-650Q4). Also list individual losses on a continuing run, including a local refusal or host discard, an unsaved prompt
lost on reconnect (R-650Q4), prompts held for a clear whose request or setup step is lost to a broken stdin, older
prompts held for a clear that is dropped (R-BWGME), and prompts the run's conversation ID prevents it sending (R-A6JEC).
A ready run whose stdin breaks outside a clear keeps its queue. Each prompt lost as it leaves that queue is listed as
undelivered, with a warning.

Keep the whole text and attachment paths, whether the agent might have read it, and its place under Up. Place it after
the last prompt row at settlement, identified by ID or as the last row without one, or first when there was no such row.
A recording comes back as its file only (R-Q6JN1). If the text no longer fits in one entry or its row was already
trimmed, keep the entry without text. File paths from a trimmed row can be lost too. Warn once per prompt,
distinguishing certain from possible loss, quoting its escaped start when available, counting its files and advising the
user to add only those missing on recall. For several together give one more warning with the prompt and file counts.
Removing waiting prompts this way gives one queue update after the warnings.

The list has room for 128 prompts and 1 MiB encoded (R-PS4ZX). Drop the oldest beyond either bound, with a warning.
Transcript trimming and a `session/load` replay leave the list alone. A successful clear empties it (R-BWGME). Each
checkpoint keeps it across viewer, app and supervisor restarts. Restart carries the record, its ID and acceptance count,
and the list, including when the host is gone. For the list alone on an in-place Replace see `INTERNALS.md`, R-BQ832.
Warnings for prompts settled by Restart open the new run after the separator, or alone when there is no carried
transcript (`CONTRACT/sessions-restart.md`, R-TK73X). When the list is nonempty, carry the run's warnings below the
separator so replay cannot erase a warning about a listed prompt. Without a transcript, rebuild only the prompt warnings
from the list. After a `session/load` replay replaces that transcript, repeat every warning given before the replay,
ahead of anything the step ending the load sends, including a prompt held during startup. That includes warnings from
attempts that never got the agent ready in the conversation they were continuing, however many Restarts failed in
between (R-A6JEC).

Accepted gaps: a prompt already written under formats 1–9 counts as read. A crash before the next checkpoint can lose a
new prompt unless its sender still holds a copy (orderly stop, R-4TAK1). A host that ends while no supervisor is
following it takes its list with it (R-8D35C). Once the host is gone the supervisor alone keeps it across failed
Restarts, including an unreachable replacement, until a new host takes over (R-KTME5) or the supervisor's own exit
(R-VVYHG).

enforced_by: test:claude/mod.rs::what_waited_goes_in_one_message_per_sender,
test:claude/mod.rs::a_stop_by_any_shared_prompt_interrupts_the_turn, test:codex/tests.rs::what_waited_starts_one_turn,
test:codex/tests.rs::a_refused_shared_start_returns_every_prompt,
test:codex/tests.rs::a_prompt_that_cannot_go_leaves_the_others_together,
test:acp/tests.rs::what_waited_goes_in_one_message, test:acp/tests.rs::a_waiting_command_goes_alone,
test:acp/tests.rs::a_new_message_goes_on_past_a_waiting_command,
test:acp/tests.rs::a_gap_lets_go_of_what_waits_behind_a_command,
test:acp/tests.rs::a_possible_command_goes_alone_before_the_agent_lists_any,
test:runtime/tests.rs::a_viewers_group_starts_one_turn,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_group_reaches_the_runtime_with_its_last_prompt,
test:crates/farhelm-supervisor/src/service/direct_stream.rs::a_group_is_bounded_and_uninterrupted,
test:codex/tests.rs::only_its_own_item_reads_an_accepted_steer,
test:runtime/tests.rs::a_replacement_keeps_only_undelivered_prompts,
test:runtime/tests.rs::a_replacement_warns_when_settling_drops_older_prompts,
test:codex/tests.rs::a_turn_that_ends_during_recovery_waits_for_history,
test:codex/tests.rs::a_late_reply_during_recovery_leaves_the_turn_to_history,
test:runtime/tests.rs::a_changed_wait_is_told_without_a_queue_change,
test:codex/tests.rs::an_accepted_steer_left_unread_is_abandoned_with_its_turn,
test:codex/tests.rs::a_steer_accepted_after_the_turn_is_never_listed,
test:codex/tests.rs::accepted_steers_count_toward_the_queue_limits,
test:claude/input.rs::merged_inputs_survive_adoption, test:claude/input.rs::only_root_evidence_counts,
test:crates/farhelm-helm/src/agent_requests.rs::claude_approval_preserves_the_agent_prompt_source,
test:crates/farhelm-helm/src/sessions_tests.rs::claude_create_pins_the_folder_shown_in_the_launcher,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::recalled_agent_prompt_keeps_its_source_across_a_remount,
test:crates/gui/farhelm-gui/src/direct_agent/view.rs::a_saved_queue_copy_expires_with_its_list_entry,
test:crates/farhelm-supervisor/src/service/core/tests/fingerprints.rs::fresh_fingerprint_binds_and_recovers_the_resolved_launch,
test:claude/mod.rs::launch_precedes_waiters_and_retraction_is_exact,
test:claude/mod.rs::restore_checks_session_and_prompt_links, test:claude/input.rs::pickup_is_atomic,
test:codex/tests.rs::recovery_settles_a_steer_before_releasing_the_queue,
test:codex/tests/switch.rs::settlement_releases_the_queue,
test:codex/recovery.rs::a_delivery_receipt_is_the_client_id_of_a_user_message,
test:codex/requests/tests.rs::a_child_does_not_hold_the_root,
test:codex/input.rs::held_input_cost_includes_its_destination,
test:runtime/tests.rs::one_prompt_has_one_fate_with_steering,
test:runtime/tests.rs::an_unanswered_steer_is_recoverable_on_either_side_of_handoff,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_after_the_host_is_gone,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_the_surviving_host_never_saved,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::failed_restarts_keep_waiting_prompts_when_the_replacement_stops_answering,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::failed_continuations_keep_warnings_until_ready,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_failed_resume_keeps_its_warning_without_a_load,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_replayed_for_restart_keeps_each_prompt_once,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_unanswered_prompt_stays_open_across_turn_splits,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::only_new_work_counts_as_reading_a_prompt,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::replayed_output_can_predate_a_write_found_at_adoption,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::later_replies_cover_an_answer_lost_in_a_gap,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_waiting_prompt_outlives_the_settled_window,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::one_prompt_has_one_fate,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_late_tool_update_does_not_prove_a_new_prompt_read,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::work_after_a_split_proves_only_the_first_prompt_read,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::input_is_refused_after_64_unread_prompts,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::exit_and_session_loss_settle_prompts_by_handoff,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::an_exit_keeps_the_unwritten_prompt_and_the_whole_waiting_queue,
test:runtime/tests.rs::restart_counts_files_after_the_unanswered_prompts_have_trimmed_out,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::every_loss_in_a_full_run_gets_its_own_saved_id,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_live_discard_lists_a_prompt_once_and_saves_it_again,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::undelivered_prompts_age_out_in_order_with_a_warning,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::an_idless_echo_survives_the_write_of_a_migrated_prompt,
test:crates/farhelm/tests/e2e/direct_agents.rs::restart_after_a_killed_agent_keeps_waiting_prompts_for_a_new_viewer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_while_starting_is_dropped_with_a_warning_when_the_session_fails,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_gap_during_adopted_setup_releases_one_prompt_to_the_old_conversation,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_queue_behind_the_running_turn,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::the_prompt_queue_has_a_byte_budget,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::a_prompt_waits_for_a_permission_request_made_between_turns,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::every_queue_change_is_one_whole_queue_update_ahead_of_the_echo,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::legacy_queue_at_its_byte_limit_keeps_its_derived_ids,
test:crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs::old_repeated_ids_keep_distinct_places_in_the_queue,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::prompts_dropped_at_the_end_leave_with_a_warning_and_one_update,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_behind_a_turn_is_in_the_snapshot_until_it_is_sent,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_prompt_held_while_starting_is_dropped_with_a_warning_when_the_session_fails,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_replacement_learns_what_no_accepted_checkpoint_holds,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_load_issues_the_restarts_warnings_again_after_its_replay,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::a_restart_carries_the_prompts_still_held,
test:crates/farhelm/tests/e2e/direct_agents.rs::queued_prompts_outlive_their_viewer_and_a_supervisor_restart,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_restart_names_each_prompt_its_run_still_held
