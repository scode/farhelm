# SentinelError and retained_failure can misclassify a host-backed direct launch as hostless

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764

## TLDR

If a directly integrated agent fails after its host started without its socket address reaching the database (for
example after a failed launch confirmation or an ambiguous create or restart), the supervisor can misclassify it on
reload as a hostless create refusal, dropping transcript access and minting a failed-before-host token that lets guarded
Delete proceed without probing the host.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Partial overlap: `review_feedback_queue/trailing-direct-agent-supervisor-status-and-exit-bugs.md` (`g17/f5`, `other`,
pending `fix code` in `TRIAGE_OUTCOMES.md:5297-5321`) already tracks `Transition::SentinelError` omitting
`entry.direct`'s socket address when `entry.direct` is `Some`. This item stays in `highest` for the new `b6ef480755`
consequence and the uncovered `publish_retained_launch` (`entry.direct == None`) +
`direct_agents::retained_failure(&row)` misclassification route, which fixing `SentinelError.address` from
`entry.direct` alone does not prevent.

### SentinelError omits direct-agent host address, letting reload misclassify host-backed direct launches as hostless retained_failure

Reviewer record `failed-run-sup/l3` (finding, log line 11); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:200-206`.

Reviewed commit: b6ef480755fe2fa7c70fdbe5435ef754b6fef764 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: If a directly integrated agent fails after its host was started without its socket
address reaching the database (for example after an interrupted/failed launch confirmation or ambiguous start/restart),
the supervisor can misclassify it on reload as a failed attempt that never started a host — dropping access to its
transcript and letting guarded Delete proceed without probing the host. Details: Commit b6ef480755 introduces
`direct_agents::retained_failure` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:200-206`), which assumes
any stored row with
`runs_direct(row.launch.agent_kind()) && row.terminal_kind == TerminalKind::AgentHost && row.terminal_address.is_empty() && matches!(row.outcome, LastOutcome::Error { .. })`
is a retained create refusal that never started an agent host, and mints a `failed-before-host` `FailedRun` token for it
on reload (`crates/farhelm-supervisor/src/service/core.rs:7514`). However, a direct-agent launch CAN have a started
agent host (`<state>/launch/<id>.<gen>.host`) and an empty `terminal_address` in SQLite when:

- `ConfirmRunning` failed in `restart_direct_session`
  (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2080-2084`) or `publish_ambiguous_direct_restart`
  (`direct_agents.rs:2263-2294`) published `entry.direct = Some(handle)` with `outcome = LastOutcome::Launching`;
- `start_direct_create` failed with `HostLeft::MayRemain` and `end_agent_host` failed (`direct_agents.rs:982-992`),
  causing `launch_reserved` (`crates/farhelm-supervisor/src/service/core.rs:12288-12300`) to call
  `publish_retained_launch` with `direct = None, terminal = None, outcome = Launching` while keeping all launch
  artifacts intact; or
- `ConfirmRunning` failed in `launch_reserved` and `end_unpublished_launch` failed (`core.rs:12414-12518`), where
  `LaunchedHost::retained_terminal` closes `direct.handle` (`direct_agents.rs:657-660`) and publishes
  `direct = None, terminal = None, outcome = Launching`. When `observe_entry`
  (`crates/farhelm-supervisor/src/service/status.rs:855-862`) or `handle_stop_session`
  (`crates/farhelm-supervisor/src/service/handlers.rs:1058-1065, 1125-1132`) subsequently reads a launch sentinel or
  wrapper failure for that generation, it constructs
  `Transition::SentinelError { address: entry.terminal.as_ref().map(|t| t.recorded_address().to_owned()), .. }`, reading
  only `entry.terminal` and never `entry.direct` (so `address` is always `None` for direct agents). SQLite therefore
  commits `LastOutcome::Error` while leaving `row.terminal_address` empty
  (`crates/farhelm-supervisor/src/store.rs:519-529, 617`). In the `publish_retained_launch` cases
  (`core.rs:12290, 12508`), `observe_entry` immediately sees `TerminalEvidence::Absent`, so committing
  `SentinelError { address: None }` also clears `LastOutcome::Launching` and makes `terminal_less_launch_may_be_live`
  return `false`. On reload (`core.rs:7514, 7569`), the supervisor starts no `DirectAgentHandle` (losing the
  host/transcript) and `retained_failure(&row)` supplies a `FailedRun::Id` authorizing Delete/Replace as if no host
  existed. Paired with finding `l2` (`still_alive_for_delete` skipping `AgentLaunchRecord` files), guarded Delete or
  `DeleteSessionOrSeal` will then sweep processes / end the host / seal the environment without ever probing whether the
  host is alive or readable. Bucket note: `highest` because the route pairs with `l2` to bypass destructive consent on
  an unprobed host (and standalone loses host tracking on reload). Fix: (1) Include `entry.direct`'s socket file name
  when building `Transition::SentinelError.address` in `status.rs:858-861` and `handlers.rs:1061-1064, 1128-1131`; (2)
  do not treat an `AgentHost` row as a hostless `retained_failure` if any `AgentLaunchRecord` exists for that
  session/generation on disk (and guard `observe_entry` against committing `SentinelError` over a `Launching` direct
  session whose `direct` handle was dropped on a retained ambiguous create).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `failed-run-sup/l3` (finding), group `failed-run-sup`, findings log line 11
