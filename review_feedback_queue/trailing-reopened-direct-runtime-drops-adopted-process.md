# Reopening a direct-agent runtime after a failed Delete or Restart drops adopted_process, disabling signal fallback on retries

Reviewed commit: 8e297b47d091906abde5d6d41fa7dd72f0deda7b

## TLDR

If deleting or restarting a directly integrated agent session fails after closing its runtime and the session's agent
host then stops responding, retrying Delete from the app (which sends a guarded Delete such as NoTabs or FailedRun) or
retrying Restart can no longer signal that stopped host to end it, even though the supervisor had already adopted and
identified that exact host process before the failure.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Reopening a direct-agent runtime after a failed Delete or Restart drops adopted_process, disabling signal fallback on retries

Reviewer record `direct-agent-delete-and-reclaim/l1` (finding, log line 14); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:3772`.

Reviewed commit: 8e297b47d091906abde5d6d41fa7dd72f0deda7b (verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none

TLDR: If deleting or restarting a directly integrated agent session fails after closing its runtime and the session's
agent host then stops responding, retrying Delete from the app (which sends a guarded Delete such as NoTabs or
FailedRun) or retrying Restart can no longer signal that stopped host to end it, even though the supervisor had already
adopted and identified that exact host process before the failure.

Details:

- In commit 8e297b47d091906abde5d6d41fa7dd72f0deda7b (#5548), `SharedState::host: Option<HostProcess>` was added in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2293` (at `eb65f30a`) so Delete and Restart can end a runtime's
  stopped/wedged host via the verified signal (`DirectAgentHandle::adopted_process` at `runtime.rs:2564`).
- However, unlike `pinned_child` (`RuntimeConfig::pinned_child` at `runtime.rs:2344`), `RuntimeConfig` does not carry
  `adopted_process` (`host` is unconditionally initialized to `None` in `DirectAgentHandle::start` at
  `runtime.rs:2410`).
- When a Delete fails after `direct.close()` (`crates/farhelm-supervisor/src/service/teardown.rs:324` ->
  `Supervisor::reopen_closed_direct_runtime` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3729`), or
  when a Restart unwinds to the previous run (`Supervisor::reopen_previous_runtime` at `direct_agents.rs:3753`, called
  at lines 3293, 3325, 3336, 3365, 3369, 3713), `reopen_previous_runtime` creates a fresh runtime via
  `start_direct_runtime_as(..., old.pinned_child())` (`direct_agents.rs:3772-3783`), carrying over `old.pinned_child()`
  but dropping `old.adopted_process()`.
- Route in shipped code: (1) A direct-agent runtime adopts its host (`adopted_process() == Some(host_proc)`). (2) A
  Delete fails after `direct.close()` (e.g., archive move failure, timeout, or another host failing to shut down), or a
  Restart fails definitively after closing the old runtime and reopens it. (3) The agent host is stopped/wedged
  (`SIGSTOP` or hung), so the reopened runtime cannot re-adopt it and `adopted_process()` remains `None`. (4) On retry,
  a guarded Delete with consent to stop the agent (e.g., `DeleteGuard::NoTabs` or `DeleteGuard::FailedRun` from the
  desktop app, where `unguarded` is `false` at `teardown.rs:383`) passes `adopted = None` (`session_hosts.rs:472`) and
  `signal_found = false` (`session_hosts.rs:1238`) to `end_agent_host_adopted` (`direct_agents.rs:2616`), which refuses
  to signal the stopped host and keeps failing. Likewise, a subsequent Restart passes `old.adopted_process()` (`None`)
  with `signal_found = false` (`direct_agents.rs:3647`) and fails to end the old host.
- Why it is wrong: `reopen_previous_runtime` already carries `old.pinned_child()` specifically because a
  dead/unresponsive host will never be re-adopted by the reopened runtime (`direct_agents.rs:3778-3782`). Dropping
  `old.adopted_process()` breaks the symmetric signal-fallback guarantee introduced in #5548 (R-FYA95, R-NNGTQ) after
  any failed Delete or Restart.
- Caveats: Unconditional Delete (`signal_found = true`) still recovers by signalling the peer found on the socket; this
  affects guarded Delete retries (like the desktop app's `NoTabs` or `FailedRun`) and Restart's old-host shutdown.
- How to verify: Add a test where a direct-agent runtime adopts its host, `reopen_closed_direct_runtime` (or a failed
  Delete/Restart) reopens the runtime while the host is `HeldStopped`, and assert
  `reopened.adopted_process() == Some(adopted)` and that a `NoTabs` Delete ends the stopped host.
- Fix: Add `adopted_host: Option<HostProcess>` to `RuntimeConfig` (initialized to `None` on fresh runtimes, passed as
  `old.adopted_process()` in `reopen_previous_runtime`), and seed `SharedState::host` from `config.adopted_host` in
  `DirectAgentHandle::start`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-delete-and-reclaim/l1` (finding), group `direct-agent-delete-and-reclaim`, findings log line 14
