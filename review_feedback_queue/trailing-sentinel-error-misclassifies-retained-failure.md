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

## Follow-up through ed4d8a9e

Commits `af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95` and `3973e39b34385c2ac0db024c13797e15df6d204a` widen the impact of
this same `SentinelError` / empty-`terminal_address` misclassification: on reload, `failed_before_host` now also
publishes `agent_ended: true`, letting host Uninstall clear `require_no_running_sessions` and letting GUI Delete/Replace
omit the unended-agent warning while the host may still run. In addition, `entry_evidence`
(`crates/farhelm-supervisor/src/service/status.rs:133`) returns `TerminalEvidence::Absent` for an unadopted unconfirmed
direct launch, letting `observe_entry` commit `SentinelError` with no address while recovery is unresolved.

From the trailing review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### failed_before_host misclassifies unconfirmed direct launches that hit SentinelError as never having started a host, publishing agent_ended: true after reload without a runtime

Reviewer record `acp-failed-and-flags/f3` (finding, log line 6); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:552`.

Reviewed commit: af0c42880c254c3fcdebf10bbf2b1c2b64d6ff95 Suggested bucket: highest (established route where
`failed_before_host` returns `true` for a direct agent launch that DID start an agent host, dropping the runtime on
reload and publishing `agent_ended: true` without reading the host — letting host Uninstall clear the host while
`farhelm-agent-host` and any wrapper-spawned background processes still run, and letting GUI Delete/Replace skip the
unended-agent warning even if the host socket is now unreadable or refused for good; because a shim sentinel or wrapper
failure means the agent binary itself did not exec and Delete's `session_hosts` still inspects the retained host launch
record, if Uninstall/consent bypass over the agent host and wrapper leftovers is judged not to cross the user-work loss
boundary, this would move to `high`) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Requires an
unconfirmed direct agent launch (`terminal_kind = AgentHost`, `terminal_address = ""`, `outcome = Launching`) whose host
actually started — for example when `ConfirmRunning` fails in `restart_direct_agent` (`direct_agents.rs:3298-3330`) or
`adopt_unconfirmed_direct` (`direct_agents.rs:1906-1954`), or after `publish_ambiguous_direct_restart`
(`direct_agents.rs:3534-3565`), or after a crash before `ConfirmRunning` where reload's `reloaded_launch_host` returned
`None` — followed by a `SentinelError` (launch sentinel or wrapper failure) and a supervisor reload on the same boot.
Interacts directly with `agent-run-adopt/f1` (`SentinelError` leaving `terminal_address` empty for direct agents). TLDR:
When a directly integrated agent's host starts but its launch confirmation write fails (or a restart is ambiguous) and
the launch then hits a sentinel or wrapper failure, the supervisor records the Error without saving the agent host's
address. After a supervisor restart, Farhelm mistakes that empty-address Error row for a failure that happened before
any host started: it never reconnects a runtime to the running agent host and immediately reports `agent_ended: true`,
so host Uninstall can proceed while the agent host (and any wrapper-spawned processes) still runs and GUI Delete/Replace
treat the session as ended without inspecting the host. Details: In `af0c4288`, `direct_agents::failed_before_host`
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:552-557`) concludes that a stored direct-agent row failed
before any host started purely from
`runs_direct(row.launch.agent_kind()) && row.terminal_kind == TerminalKind::AgentHost && row.terminal_address.is_empty() && matches!(row.outcome, LastOutcome::Error { .. })`.
On reload (`crates/farhelm-supervisor/src/service/core.rs:7633`), that flag is stored in `RunCells::failed_before_host`,
and `error_agent_ended` (`crates/farhelm-supervisor/src/service/status.rs:349-357`) returns `true` whenever `direct` is
`None`, `entry.terminal` is `None`, and `entry.run.failed_before_host` is `true`. However,
`(AgentHost, terminal_address == "", Error)` does NOT prove no host started: (1) `observe_entry`
(`crates/farhelm-supervisor/src/service/status.rs:868-875`) and `stop_session`
(`crates/farhelm-supervisor/src/service/handlers.rs:1093-1100`, `1160-1167`) construct `Transition::SentinelError` with
`address: entry.terminal.as_ref().map(|t| t.recorded_address().to_owned())`, which is always `None` for direct agents
because their host handle lives in `entry.direct`, not `entry.terminal`. (2) Thus, whenever an unconfirmed direct launch
whose host started (`ConfirmRunning` failed in `adopt_unconfirmed_direct` `direct_agents.rs:1906-1954` or
`restart_direct_agent` `direct_agents.rs:3298-3330`, or `publish_ambiguous_direct_restart` `direct_agents.rs:3534-3565`,
or a reload where `reloaded_launch_host` returned `None`) records a sentinel or wrapper failure, SQLite commits
`LastOutcome::Error` while leaving `terminal_address` empty (`""`). (3) On the next supervisor reload,
`core.rs:7212-7226` short-circuits `LastOutcome::Error` rows before `reloaded_launch_host` (and `awaits_confirmation` at
`direct_agents.rs:226` only checks `Launching` rows), so `core.rs:7698` sets `entry.direct = None` and `core.rs:7633`
sets `failed_before_host = true`. (4) Consequently, `ListSessions` reports
`SessionStatus::Error { agent_ended: true, failed_run: None, .. }` without any runtime ever inspecting the host —
violating `crates/farhelm-supervisor/src/service/status/CONTRACT.md` `R-CF6Z6` ("the stored row proves the launch failed
before any host started ... a missing runtime proves nothing about its process"). This allows
`require_no_running_sessions` (`crates/farhelm-helm/src/provisioning/service.rs:4102-4106`) to clear host Uninstall
while `farhelm-agent-host` (and any wrapper-spawned background processes) is still running, hides the host from `Stop`,
and lets GUI Delete/Replace omit the unended-agent warning even if the host socket is unreadable or refused for good.
Verification: in a supervisor test, start a direct-agent host whose `ConfirmRunning` fails (leaving
`terminal_address == ""` and `Launching`), let the launch fail with a sentinel or wrapper failure so `observe_entry`
commits `SentinelError`, reload the supervisor on the same boot, and observe `entry.direct.is_none()`,
`entry.run.failed_before_host == true`, and `ListSessions` reporting `agent_ended: true` while the agent host is still
alive. Fix: (a) preserve the direct host's socket name in `Transition::SentinelError::address` in `status.rs:871` and
`handlers.rs:1096, 1163` (from `entry.direct` when present, matching `entry.terminal`); AND (b) do not treat
`(AgentHost, terminal_address.is_empty(), Error)` as conclusive proof of "failed before host" without also verifying no
host launch record exists for that generation (or recording an explicit durable flag when a pre-host failure row is
created/restored, and/or running `reloaded_launch_host` for empty-address `Error` rows on same-boot reload).

### Corroborating record: entry_evidence returns Absent for an unadopted unconfirmed direct launch, letting observe_entry commit SentinelError with no address while recovery is unresolved

Reviewer record `agent-run-adopt/f4` (finding, duplicate, log line 10); location:
`crates/farhelm-supervisor/src/service/status.rs:133`.

Reviewed commit: 3973e39b34385c2ac0db024c13797e15df6d204a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: interacts with `acp-failed-and-flags/f3` (`failed_before_host` reading `Error` + empty address as
`agent_ended: true`), and shares `SentinelError` address-loss with `f1` item 2, but has a distinct trigger (no SQLite
write failure required: triggered whenever `<state>/agents` is refused or host recovery is unresolved at reload).
Caveats: Triggering requires an unconfirmed direct-agent launch (`Launching`, `terminal_address = ""`) whose shim wrote
a launch sentinel (so the agent binary itself did not exec, though the agent host still lives) combined with unresolved
recovery at reload (e.g., `<state>/agents` refused per `R-9K9QQ`, unreadable host, or first stage still running per
`R-HQJ57`). For a still-running agent with no sentinel, `observe_entry` does not misclassify or settle launch reads
because `wrapper_failure_detail` requires `terminal_dead`, `interrupted_preparation_detail` requires
`!row.terminal_address.is_empty()`, `settle_launch_reads` requires `terminal_dead || launch_boot_ended || Interrupted`,
and `observation(&Launching, None)` is `None`. TLDR: If a directly integrated agent fails to start after its host
spawned but before its socket was saved, and Farhelm restarts while the agent socket folder is refused or the host
cannot be read, the supervisor immediately records the error without a host address and never reconnects to that host
once the folder is fixed. Details: Under commits `14a00df291410b1010f5d6b3a22c7e3d1f0ea4fc` (`R-9K9QQ`) and
`3973e39b34385c2ac0db024c13797e15df6d204a` (`R-1PMHJ`, `R-HQJ57`), an unconfirmed direct-agent launch
(`TerminalKind::AgentHost`, `LastOutcome::Launching`, `terminal_address = ""`) whose reload lookup
(`reloaded_launch_host` at `crates/farhelm-supervisor/src/service/core.rs:7241-7265`) is unresolved (e.g., refused
`<state>/agents`, unreadable host, or running first stage) stays in `self.sessions` with `entry.direct = None` and
`outcome = LastOutcome::Launching` so a later keyed retry or restart can recover it once the cause clears.

However, `entry_evidence` (`crates/farhelm-supervisor/src/service/status.rs:133-138`) maps `entry.direct == None`
through `terminal_evidence(None)` to `TerminalEvidence::Absent` rather than `TerminalEvidence::Unattributed`. In
`observe_entry` (`crates/farhelm-supervisor/src/service/status.rs:773-883`), `TerminalEvidence::Absent` bypasses the
`Unattributed` early return (`status.rs:788-796`, which prevents an unreadable terminal host or a `Link::Unavailable`
direct runtime from recording anything, sentinel included). Consequently, `observe_entry` reads `<id>.<gen>.sentinel`
(`status.rs:824`) and commits `Transition::SentinelError { inferred: false, detail, address: None }`
(`status.rs:868-875`).

That moves the row out of `Launching` to `LastOutcome::Error` while keeping `terminal_address = ""`. Once
`<state>/agents` becomes private again or on the next supervisor restart, `awaits_confirmation`
(`direct_agents.rs:226-230`) is `false` (it requires `Launching`), so neither reload nor
`recover_unconfirmed_direct_launch` ever re-adopts the agent host (`terminal_missing: true`, host output unreachable,
violating `R-9K9QQ` and `R-HQJ57`), and on reload `failed_before_host` (`direct_agents.rs:552`) treats the row as having
failed before any host started (amplifying `acp-failed-and-flags/f3`). (Separately, if `entry.direct == None` ever
occurs on a `Running` or `StopRequested` direct-agent row — e.g., `agent_socket_path` error at `core.rs:7709-7713` or
`f1` item 3 — `TerminalEvidence::Absent` also lets `observation` at `status.rs:681` commit
`ObservedExit { exit_code: None }` on the first tick.)

Verification: trace reload of an unconfirmed `AgentHost` row with a launch sentinel on disk while `<state>/agents` has
mode `0755`, followed by one ticker pass (`observe_entry`): `entry_evidence` returns `Absent`, `observe_entry` commits
`SentinelError { address: None }`, and after restoring `0700` and reloading, `awaits_confirmation` returns `false` and
no runtime starts.

Fix: return `TerminalEvidence::Unattributed` from `entry_evidence` when `entry.direct.is_none()` and
`super::core::runs_direct(entry.info.agent_kind)` on an unsettled/unconfirmed launch (whenever
`!entry.run.failed_before_host`, or while `recorded == LastOutcome::Launching`), so `observe_entry` records nothing
while host recovery is unresolved — matching `Link::Unavailable` and unreadable terminal hosts.

### Follow-up provenance

- `acp-failed-and-flags/f3` (finding), group `acp-failed-and-flags`, findings log line 6
- `agent-run-adopt/f4` (finding, duplicate), group `agent-run-adopt`, findings log line 10
