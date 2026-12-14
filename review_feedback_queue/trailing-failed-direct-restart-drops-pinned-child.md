# Failed direct Restart drops its pinned child root when shutting down the new host fails

Reviewed commit: dc674e3ef3c12d99c27a5d400a8de90c93493469

## TLDR

When a direct-agent Restart fails partway and shutting down the replacement host returns an error, Farhelm discards the
child process it had already pinned instead of passing it to the process sweep on unscoped hosts.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Failed direct Restart drops its pinned child root when shutting down the new host fails

Reviewer record `agent-run-reap/l1` (finding, log line 3); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2467`.

Revision: closing lead l1 as a confirmed finding after verifying all callers of end_agent_host_rooted and comparing
against end_earlier_agent_hosts and SessionAgentHosts::end.

Reviewed commit: dc674e3ef3c12d99c27a5d400a8de90c93493469 Suggested bucket: other (process-cleanup and failed-restart
recovery correctness on a rare failure path; does not directly lose user data, credentials, or user-owned work.
Uncertainty: if a second Restart subsequently launches another agent on the same conversation while the unpinned
failed-restart child is still running and mutating the same workspace on an unscoped host, concurrent writes could
degrade UX (`high`), though reaching that requires an unscoped host, an unfinished Restart host spawn, a host
crash/wedge between pin_child and Shutdown, and an unmarked or SIGHUP-ignoring child). Confidence: confirmed
(established directly from source analysis; no runtime reproduction executed). proposed_drop: none possible_cover: none
Caveats: Affects failed direct-agent Restarts with HostLeft::MayRemain on unscoped launches (macOS or Linux without a
usable systemd user manager) when the replacement agent host dies or fails to confirm Shutdown after pin_child already
succeeded. Scoped launches still sweep the new generation's systemd scope. TLDR: If restarting a directly integrated
agent fails partway through starting its replacement and the replacement host dies or stops responding while being shut
down, Farhelm discards the process identity it already recorded for the new agent. On macOS or Linux hosts without
systemd scopes, that failed launch's unmarked or hangup-ignoring processes can then survive the cleanup and remain
unreachable to later Stop, Restart, or Delete attempts. Details: In
crates/farhelm-supervisor/src/service/core/direct_agents.rs at commit dc674e3ef3c12d99c27a5d400a8de90c93493469 (still
present unchanged at ed4d8a9e425a8ac22f1a643d9286606d8dddab8b lines 2541-2576, 3231-3253, 3534-3549):

1. `Supervisor::end_agent_host_rooted` (lines 2434-2469) pins the child via `pin_child(&mut connection).await` (lines
   2444-2466). When `pin_child` itself errors, lines 2457-2460 call `self.agent_host_confirmed_gone(socket).await` and
   return `Ok(None)` if the host died. However, at line 2467 `self.shut_down_agent_host(socket, connection).await?;`
   neither checks `self.agent_host_confirmed_gone(socket).await` on error (unlike `end_earlier_agent_hosts` at lines
   2248-2255 / HEAD 2345-2352 and `SessionAgentHosts::end` at session_hosts.rs:1218-1222) nor returns the already-pinned
   `root`.
2. In `Supervisor::restart_direct_session`'s `HostSpawnFailure` unwind (lines 3032-3054), `Err(why)` from
   `end_agent_host_rooted` sets `(remaining, root) = (Some(socket), None)` (line 3040), discarding `root`.
   `reap_process_tree` at lines 3046-3054 then runs with `None` as its root.
3. Because `remaining` is `Some(socket)`, `publish_ambiguous_direct_restart` (lines 3321-3348) publishes the session on
   the new generation as `Launching` and starts a fresh runtime via
   `self.start_direct_runtime(id, generation, launch.agent_kind(), socket)` (line 3336), which passes
   `pinned_child: None`.
4. Two concrete consequences follow:
   - If the replacement host died between `pin_child` and `Shutdown` (for instance killed or crashed before sending
     `Goodbye`), `shut_down_agent_host` returns `Err`. Instead of confirming it gone and doing a definitive unwind with
     the pinned `root`, Restart takes the ambiguous branch without `root`, skips the unmarked child in
     `reap_process_tree`, and starts a runtime with `pinned_child: None` that immediately hits `ConnectError::Gone` ->
     `Link::Gone` without ever adopting or pinning the child. Any unmarked or SIGHUP-ignoring child started by that
     failed Restart now has no pin anywhere in the session, violating `R-KQHJK` and `R-6EZDQ`.
   - If the replacement host is wedged and fails to confirm `Shutdown`, discarding the already-pinned `root` causes both
     the immediate `reap_process_tree` and the published `Launching` runtime to lack the root that was already verified
     before the shutdown timed out. How to verify: Inspect `end_agent_host_rooted` (direct_agents.rs:2434-2469), its
     caller in `restart_direct_session` (lines 3032-3054), and `publish_ambiguous_direct_restart` (lines 3321-3337), or
     inject `agent_host_shutdown_fault` / kill the host between `pin_child` and `Shutdown` on an unscoped direct-agent
     failed Restart and observe `reap_process_tree` receiving `None` and the published runtime holding
     `pinned_child() == None`. Fix: In `end_agent_host_rooted`, if `shut_down_agent_host` returns `Err` and
     `self.agent_host_confirmed_gone(socket).await` is true, return `Ok(root)` so the caller sweeps `root` and unwinds
     definitively. When shutdown still fails, return the already-pinned `Option<ProcessRoot>` alongside the error (e.g.
     a small outcome struct or `Result<Option<ProcessRoot>, (String, Option<ProcessRoot>)>`) so `restart_direct_session`
     still passes `root` to `reap_process_tree` and forwards `root` as `pinned_child` into
     `publish_ambiguous_direct_restart` -> `start_direct_runtime_as`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-run-reap/l1` (finding), group `agent-run-reap`, findings log line 3
