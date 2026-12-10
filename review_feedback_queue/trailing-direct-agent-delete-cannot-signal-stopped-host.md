# Unconditional Delete cannot signal a stopped or unresponsive agent host, leaving sessions undeletable

Reviewed commit: e527fe25521065371268a7bc79ed0d141f73fc15

## TLDR

If a directly integrated agent's host process becomes stopped (`SIGSTOP`) or unresponsive, even an unconditional Delete
cannot terminate it and leaves the session permanently undeletable until you manually kill the process outside Farhelm.
The sweep contract's R-FYA95/R-JTD92 summaries and R-1P2ZG also conflict with this behavior.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### end_agent_host treats Goodbye/EOF as confirmed exit without waiting for host exit or falling back to verified signal after proving session ownership

Reviewer record `g16/f6` (finding); location: crates/farhelm-supervisor/src/service/core/direct_agents.rs:1366-1415
(commit e527fe255).

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: When deleting or restarting a directly integrated agent session, the supervisor assumes the agent host has
exited as soon as it receives `Goodbye` (or the socket closes), without verifying the process is actually gone or
falling back to a verified signal if shutdown fails. Under load or if the host hangs after `Goodbye` or during
`Shutdown`, Delete can remove the session record while the host is still alive, or leave the session stuck undeletable
even after confirming the host belongs to that session. **Details**:

- In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1366-1415` (`end_agent_host`), once
  `AgentConnection::connect_with` succeeds and `agent_host_tag_refusal(&info.tag, session_id)` returns `None` (proving
  the host belongs to `session_id`, with `connection.peer()` known), lines 1396-1413 call `connection.shutdown().await`
  and immediately treat `Ok(_)` as confirmed exit, calling `self.remove_ended_socket(socket).await` and returning
  `Ok(())`.
- `AgentConnection::shutdown()` (`crates/farhelm-supervisor/src/hosts/agent_client.rs:469-482`) returns `Ok(true)` on
  `Goodbye` and `Ok(false)` on connection close after `Shutdown` was flushed; it does _not_ wait for the agent host
  process to exit.
- Compare with `end_host_tagged_for` for terminal hosts
  (`crates/farhelm-supervisor/src/service/core/host_launch.rs:775-824`) and `hosts::stop::shut_down`
  (`crates/farhelm-supervisor/src/hosts/stop.rs:62-64`, R-SCC4F, R-J8B55): "'Stopped' means confirmed: the host's
  process was seen gone (or, when the platform named no process, its socket file was), or nothing served the socket. A
  `Goodbye` or a closed connection is not enough." Terminal host shutdown waits up to `END_WAIT` for the verified peer
  process to exit and falls back to `terminate_verified` (`SIGTERM`, `SIGCONT`, `SIGKILL`) if `Shutdown` fails or the
  process lingers.
- Two concrete failure modes in `end_agent_host`:
  1. Premature confirmation: `end_agent_host` returns `Ok(())` on `Goodbye`/EOF while the agent host is still alive;
     `remove_ended_socket` re-checks goneness and may leave the socket behind if the host has not closed it yet, while
     Delete immediately removes the launch record and DB row (violating the premise of R-ZS4XF/R-45HRB that Delete ends
     every recorded host before removing records and row, and leaving the still-exiting host/socket orphaned).
  2. No verified-signal fallback on a proven host: even _after_ `agent_host_tag_refusal(&info.tag, session_id)` proved
     the host belongs to `session_id`, if `connection.shutdown().await` times out or returns an error (or the host
     stalls after `Goodbye`), `end_agent_host` does not fall back to `terminate_verified(&peer, socket)` (unlike
     `R-J8B55` / `end_host_tagged_for`), leaving Delete and Restart permanently unable to end a wedged host (note:
     refusing to signal an _unreadable_ or _foreign_ host remains required by R-HADPJ/R-BYFGV, and is not contested
     here).
- How to verify: compare `direct_agents.rs:1395-1414` against `host_launch.rs:792-823` and `agent_client.rs:469-482`.
- Fix: after `agent_host_tag_refusal(&info.tag, session_id)` passes, capture `let peer = connection.peer();`, run
  `connection.shutdown().await`, then confirm the host process has exited (polling `peer` / socket goneness up to
  `END_WAIT`), and if `shutdown()` failed or the proven `peer` did not exit, fall back to
  `terminate_verified(&peer, socket)` before calling `remove_ended_socket` and returning `Ok(())`. **possible_cover**:
  none **proposed_drop**: none

### Unconditional Delete cannot signal a stopped or unresponsive agent host, leaving sessions permanently undeletable and contradicting sweep/CONTRACT.md R-FYA95/R-JTD92 summaries

Reviewer record `g17/f6` (finding); location: crates/farhelm-supervisor/src/service/sweep/CONTRACT.md:258 (commit
e527fe255).

**Turn 2 revision**: Upgraded suggested bucket from `other` to `high` per `review_feedback_queue/AGENTS.md`, "Priority
buckets" (`high`: "bugs that materially degrade the user experience, either through severe rare failures or moderate
common ones"): when an agent host becomes stopped (`SIGSTOP`) or unresponsive, even an unconditional Delete fails
indefinitely, leaving the session permanently undeletable from the GUI and CLI until the user manually SSHs in to kill
`farhelm internal agent-host`.

**Reviewed commit**: e527fe25521065371268a7bc79ed0d141f73fc15 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: If a directly integrated agent's host process becomes stopped (`SIGSTOP`) or unresponsive, even an
unconditional Delete cannot terminate it and leaves the session permanently undeletable until the user manually kills
the process outside Farhelm; `sweep/CONTRACT.md`'s R-FYA95/R-JTD92 summaries and R-1P2ZG also conflict with this
implementation. **Details**: In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:1366-1414`,
`Supervisor::end_agent_host` only attempts to connect and send `Shutdown` over the agent-host socket, returning `Err`
without falling back to a verified process signal (`hosts::stop::signal`) whenever the host does not answer usefully
(stopped, wedged, or unresponsive). Unlike terminal hosts (`crates/farhelm-supervisor/src/service/session_hosts.rs`),
agent hosts track no adopted `HostProcess` on `DirectAgentRuntime` and perform no peer-credential/command-line
verified-signal fallback on unconditional Delete.

This produces both a severe user-visible failure and a spec-soundness contradiction in
`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`:

1. **Functional failure (`high`, permanently undeletable session)**: Violates `CONTRACT/sessions-delete.md` **R-K3WPG**
   ("Delete removes the session and its stored state in any state") and `sweep/CONTRACT.md` **R-JTD92** (lines 239-244:
   "Something at a recorded socket that does not answer usefully (stopped, wedged, busy, ...) whose process is known
   (the connection's peer credentials, or the process naming the socket): ... an unconditional Delete ends that process
   with the verified signal after the sweep"). Terminal hosts explicitly implement and e2e-test this fallback
   (`delete_ends_a_stopped_host_agent_with_the_verified_signal`,
   `a_stopped_recorded_host_is_guarded_and_then_signalled`).
2. **Spec-edit soundness defect** (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts" — Spec edits):
   `R-FYA95`'s summary line (`sweep/CONTRACT.md:92-93`) states "After the sweep Delete ends every host at once:
   `Shutdown`, else the verified signal to the adopted process, never whatever now serves the socket" and `R-JTD92`'s
   summary line (`sweep/CONTRACT.md:90-91`) states "unconditional Delete signals its known process without a sweep
   root", with neither summary naming or pointing to the agent-host exception added in `R-FYA95`'s detail
   (`sweep/CONTRACT.md:258-261`: "A directly integrated agent's agent host has no adopted process to signal ... A host
   whose tag names another session or cannot be read is neither shut down nor signalled, and the session is kept for a
   retry"). `R-FYA95`'s detail also contradicts `R-JTD92` (which has no agent-host carveout even in its detail), omits
   any "Accepted gap" declaration or rationale, and leaves `R-1P2ZG` (`sweep/CONTRACT.md:329-335`, "Undeletable until a
   person acts") silent on stopped/unresponsive agent hosts.

Fix: Track the adopted agent-host `HostProcess` (peer credentials / verified command line ending with `--socket <path>`)
and fall back to verified `hosts::stop::signal` on unconditional Delete in `end_agent_host` (matching `session_hosts.rs`
for terminal hosts), and update `R-FYA95`'s detail accordingly — or, if the limitation is intentionally accepted by the
maintainer, explicitly declare it as an accepted gap with rationale in `R-1P2ZG` and qualify the `R-FYA95` and `R-JTD92`
summary lines. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g16/f6` (finding, duplicate), group `g16-direct-agent-supervisor-core-module-and-tests`, findings log line 7
- `g17/f6` (finding, verified), group `g17-direct-agent-supervisor-lifecycle-helm-proto`, findings log line 17
