+++
summary = "The in-session reporters: farhelm internal hook and internal goose-hook, their silence, budget and report drop."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/launch","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/store"]
implements = ["sessions-restart","agent-integration","harness-claude","harness-codex","harness-muse","harness-grok","harness-antigravity","harness-goose","harness-pi","harness-omp"]

[[owns]]
path = "crates/farhelm/src/goose_hook.rs"
tag = "move"
reason = "Goose's MCP reporter, part of the same reporter family"

[[owns]]
path = "crates/farhelm/src/hook.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm/src/main.rs"
tag = "move"
reason = "hook dispatch (InternalCmd::Hook, GooseHook) belongs in src/hook once main.rs is split"
shared_with = ["crates/farhelm","crates/farhelm/src/agent"]
+++

# The in-session reporters

What the supervisor and the agents' vendors may rely on from `farhelm internal hook` and `farhelm internal goose-hook`,
the short-lived callbacks that report which conversation a session's agent is using. The supervisor's side (admitting a
report, attributing it to a launch, applying it) is in the supervisor's capture module; the hook command lines running
sessions hold are in the running-sessions shared contract.

## Summary

- R-NVQND: The hook never talks to or waits for the supervisor: it reads the payload (bounded at 30 s), records its
  process ancestry, writes its report atomically into the session's report directory when it can (exceptions: R-Z9T8Q,
  R-86WE2), and exits 0.
- R-M5VE1: Both injected Muse callbacks carry `--session-id` and `--supervisor-socket`; otherwise the hook needs the
  session id, socket and token from its environment; the token never appears in the hook command or the report.
- R-86WE2: A hook never writes a report that names a sub-agent.
- R-2XD34: Antigravity's `SessionStart` (after the first prompt) and `Stop` each report a conversation ID and transcript
  path from its camelCase payload, under the same process pin as Claude and Muse (detail).
- R-B8WFP: The Grok hook parser accepts snake_case and camelCase for session id, event name and transcript path, and
  duplicate spellings must agree after event-name normalization. See R-8JX2B for the child marker.
- R-8JX2B: Grok's `subagentType` and `subagent_type` map to the same child marker. Conflicting spellings and
  child-marked callbacks are refused at the common doorway before vendor I/O.
- R-3ZGTQ: Beyond R-F9NYV (it always prints `{}` and a newline), the Antigravity callback writes that reply after its
  report attempt, ignores `--announce`, exits zero and keeps stderr quiet.
- R-0S6BN: The Goose reporter's empty MCP interface reports `AGENT_SESSION_ID` only when current Farhelm credentials
  enable it, and carries the instructions pointer in its initialize result.

## Rules

### R-NVQND: The hook stays out of the supervisor's way

Beyond R-Z9T8Q (a hook that cannot do its job gives up silently within a bounded time): the payload read is bounded at
30 s, for a vendor that holds stdin open, under the 60 s outer timers Farhelm sets or documents; Pi and OMP keep their
published 2 s child timers. The report goes into `hook-reports/<session-id>/` under the state directory, the parent of
the supervisor socket.

enforced_by: test:crates/farhelm/src/hook.rs::a_blocking_payload_reader_gives_up_at_the_budget,
test:crates/farhelm/src/hook.rs::a_good_payload_is_written_with_its_ancestry, review

### R-M5VE1: Where a report goes

A complete explicit pair of `--session-id` and `--supervisor-socket` takes precedence over the environment. Without one
the hook reads its environment, which must hold the session id, the socket and the token before a report is written.

Why: Muse Code 1.4.24 strips Farhelm's environment from hook children.

enforced_by: test:crates/farhelm/src/agent_client.rs::the_hook_uses_a_complete_explicit_pair_before_its_environment,
test:crates/farhelm/src/agent_client.rs::the_hook_credential_needs_all_three_readable_values,
test:crates/farhelm/src/hook.rs::muse_writes_from_an_explicit_pair_after_its_environment_was_scrubbed, review

### R-86WE2: No sub-agent reports

Why: such a report would take the slot of a pending report from the session's own agent and then be refused.

enforced_by: test:crates/farhelm/src/hook.rs::a_subagent_report_is_not_written

### R-2XD34: Antigravity's reports

The adapter accepts the camelCase `conversationId`, `hookEventName` and `transcriptPath` and checks that any vendor
discriminator agrees. Each of the two events can select a conversation on its own; Antigravity's process pin tells
separate processes apart the way Claude's and Muse's does.

enforced_by: test:crates/farhelm/src/hook.rs::antigravity_accepts_only_its_lifecycle_payloads, review

### R-B8WFP: Grok's two spellings

The parser accepts the observed snake_case and camelCase spellings for session id, event name and transcript path, and
requires duplicate spellings to agree after event-name normalization.

enforced_by: test:crates/farhelm/src/hook.rs::grok_accepts_agreeing_dual_spellings_and_normalizes_the_event,
test:crates/farhelm/src/hook.rs::grok_rejects_conflicting_or_malformed_callback_fields

### R-8JX2B: Grok's child marker

enforced_by: test:crates/farhelm/src/hook.rs::grok_child_prompts_preserve_the_pending_parent_report, review

### R-3ZGTQ: The Antigravity callback's reply

It writes the `{}` after its report attempt.

enforced_by: test:crates/farhelm/src/hook.rs::antigravity_hook_response_ignores_announce, review

### R-0S6BN: The Goose reporter

The `farhelm-reporter` MCP server exposes no tools and no resources.

enforced_by: test:crates/farhelm/src/goose_hook.rs::initialization_keeps_instructions_launch_scoped, review
