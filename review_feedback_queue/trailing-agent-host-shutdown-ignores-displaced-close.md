# shut_down_agent_host discards AgentConnection::shutdown's goodbye flag and treats displaced closes as confirmed

Reviewed commit: 4cb2812e01c24154fcabec964500f62629b8c889

## TLDR

If another connection displaces the supervisor while it is shutting down an agent host, Farhelm ignores that no shutdown
confirmation arrived and treats the host as stopped anyway, potentially leaving an unrecorded agent host running after
Delete, Restart, or rollback (borderline `high`/`other`).

## Details

Bucket: `high`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### shut_down_agent_host discards AgentConnection::shutdown's goodbye bool and treats a displaced close as confirmed shutdown

Reviewer record `agent-run-delete/f3` (finding, log line 8); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2606-2615`.

Revision (Turn 2): expanded caller audit across all 8 call sites of
`shut_down_agent_host`/`end_agent_host`/`end_agent_host_rooted`, verified `agent_host_found_gone` behavior
(`remove_ended_socket_file` vs `forget_driven_agent_host`), and documented interaction with `agent-run-reap/l1`.

Reviewed commit: 4cb2812e01c24154fcabec964500f62629b8c889 (lines cited at pinned head
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: high (bucket uncertainty: leaving an unlisted agent host
running after Delete, Restart, or rollback is a rare severe correctness failure violating R-GPRZM and R-BYFGV; it does
not directly destroy user-owned data/credentials so it is below `highest`, though on `end_agent_host_rooted` or
`end_earlier_agent_hosts` an unrecorded surviving host can remain alongside a restored or newly restarted agent; if the
narrow displacement race window makes this too rare for `high`, `other` would apply) Confidence: confirmed
proposed_drop: none possible_cover: none Caveats: Requires the agent-host connection to be closed without `Goodbye`
after the 5-byte `Shutdown` frame has been written into the local Unix socket buffer (for example, displaced by a
concurrent `take_over = 1` connection such as the closing runtime's own in-flight `AgentConnection::connect_with` after
non-blocking `direct.close()` / `old.close_if()`). `agent_host_found_gone` does NOT unlink a live host's socket file
because `remove_ended_socket_file` (`service/core/host_launch.rs:1111-1126`) checks `GoneHost::ended_at` first, though
`forget_driven_agent_host` (`direct_agents.rs:1682-1689`) does drop the socket from `agent_hosts_driven_here`. TLDR:
When shutting down a direct agent's host during Delete, Restart, or failed-launch rollback, Farhelm treats a connection
that closed without a `Goodbye` reply as a confirmed shutdown instead of checking whether the host actually exited, so
Delete can remove the session and its launch records—or Restart can delete an earlier/old launch record and
proceed—while the agent host is still running. Details: Commit `4cb2812e01c24154fcabec964500f62629b8c889` extracted
`Supervisor::shut_down_agent_host` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:2591-2622`) as the
single shutdown path for verified agent hosts. Inside `shut_down_agent_host`:

```rust
let shut_down = match faulted {
    Some(error) => Err(error),
    None => connection
        .shutdown()
        .await
        .map(drop)
        .map_err(|error| error.to_string()),
};
match shut_down {
    Ok(()) => {
        self.agent_host_found_gone(socket).await;
        Ok(())
    }
    ...
}
```

`AgentConnection::shutdown` (`crates/farhelm-supervisor/src/hosts/agent_client.rs:469-482`) returns
`Result<bool, ClientError>`: `Ok(true)` when `Goodbye` arrived, and `Ok(false)` on
`Err(ClientError::Closed) if self.outbound.is_empty()` — i.e., the 5-byte `Shutdown` frame entered the kernel socket
buffer and then the connection closed with NO `Goodbye`. Per `crates/agent-host/CONTRACT.md` (R-P9XSW) and
`crates/terminal-host/SPEC.md` ("Connections and version negotiation"), when another client connects with
`take_over = 1`, the host closes the previous client's connection without sending `Goodbye` and drops any unread frames
it sent, while the host itself keeps running.

A concrete shipped-code race triggers this whenever a non-blocking runtime close immediately precedes `end_agent_host`:
`direct.close()` (`teardown.rs:653`, `end_unpublished_launch` at `direct_agents.rs:1748`, ConfirmRunning-raced-Delete at
`direct_agents.rs:3313`) and `old.close_if(...)` (`direct_agents.rs:3028` before ending `old` at `:3376`) set the closed
flag without waiting for the runtime's background task (`direct_agent/runtime.rs:2656-2675`) to finish an in-flight
`AgentConnection::connect_with` (`take_over = 1`). If that in-flight `connect_with` (or any concurrent takeover) lands
right as `shut_down_agent_host` writes `Shutdown`, the host closes `shut_down_agent_host`'s socket without acting on
`Shutdown`, `connection.shutdown().await` returns `Ok(false)`, and `.map(drop)` turns `Ok(false)` into `Ok(())`:

1. `SessionAgentHosts::end` (`service/session_hosts.rs:1199` `Held`, `:1218` `Ours`): Delete removes all launch records
   and deletes the session row while the agent host is still running (violating R-GPRZM and R-BYFGV).
2. `end_earlier_agent_hosts` (`direct_agents.rs:2346`): on Restart, removes the settled earlier launch's `.host` record
   (`:2356`) and proceeds to spawn a new agent while the earlier host is still running and now unrecorded (contradicting
   `EarlierHost`'s own doc comment at `direct_agents.rs:1073-1076`).
3. `restart_direct_session` (`direct_agents.rs:3314` ConfirmRunning-raced-Delete; `:3376` ending `old` after publishing
   the new run): removes the `.host` record while the agent host is still running.
4. `end_unpublished_launch` (`direct_agents.rs:1749`) and failed create spawn unwind (`direct_agents.rs:1597`): removes
   the launch record / drops the launching row while the agent host is still running.
5. `settle_failed_direct_restart_host` (`direct_agents.rs:2412`): retires the pending startup scope-cleanup obligation
   and deletes its record while the failed Restart's host is still running.
6. `end_agent_host_rooted` (`direct_agents.rs:2574`): returns `Ok(root)` on failed direct Restart unwind, so Restart
   treats the failure as definitive (`remaining = None`), deletes the unconsumed spec, and restores the previous run
   while the new host may still run.

In all six paths, `agent_host_found_gone(socket)` (`direct_agents.rs:2657-2660`) calls `remove_ended_socket` (which
checks `GoneHost::ended_at` at `host_launch.rs:1111-1126` and therefore does NOT unlink a live host's socket file) and
`forget_driven_agent_host(socket)` (which removes the socket from `agent_hosts_driven_here`, causing any later
re-adoption by this supervisor to treat the surviving host as post-supervisor-start and clear its YOLO latch under
R-P951M). By contrast, terminal hosts in `hosts/stop.rs:568-577` (`after_shutdown`) explicitly note "A `Goodbye`, or a
connection that ended once `Shutdown` was written whole: neither is a confirmation" and verify exit via `ended(...)`.

Cross-group note (`agent-run-reap/l1`): Fixing `shut_down_agent_host` to return `Err` on `Ok(false)` (rather than
confirming via `agent_host_confirmed_gone`) also increases the paths where `end_agent_host_rooted`
(`direct_agents.rs:2574`) fails after `pin_child` succeeded; `end_agent_host_rooted` currently omits
`agent_host_confirmed_gone` on `shut_down_agent_host` error and drops the already-pinned `root`, causing failed Restart
unwind (`direct_agents.rs:3234-3252`) to sweep without `root` and `publish_ambiguous_direct_restart` (`:3549`) to start
a runtime with `pinned_child: None`. Checking `agent_host_confirmed_gone` on `Ok(false)` inside `shut_down_agent_host`
(or returning `Err` and fixing `end_agent_host_rooted` / `settle_failed_direct_restart_host` to check
`agent_host_confirmed_gone` and preserve `root`) avoids regressing real host-died-before-Goodbye cases.

Verification: Inspect `direct_agents.rs:2606-2615` alongside `hosts/agent_client.rs:477-480`,
`direct_agent/runtime.rs:2656-2675`, `teardown.rs:652-658`, `service/core/host_launch.rs:1111-1126`, and
`hosts/stop.rs:568-577`. In a test where a kept `AgentConnection` is displaced by another client right after `Shutdown`
is queued/flushed (so `shutdown()` returns `Ok(false)`), `shut_down_agent_host` returns `Ok(())` even though
`agent_host_answers(socket)` is still true.

Fix: In `shut_down_agent_host`, match `connection.shutdown().await` on `Ok(true)` vs `Ok(false)` instead of
`.map(drop)`. Treat `Ok(false)` (closed without `Goodbye`) as unconfirmed (`Err` unless
`self.agent_host_confirmed_gone(socket).await` confirms `ConnectError::Gone`, as `hosts/stop.rs:568-577` verifies exit).
Additionally, await `Link::Closed | Link::Gone` (with a bounded timeout, like `close_direct_agents`) after
`direct.close()` / `old.close_if()` where possible, and coordinate with `agent-run-reap/l1` in `end_agent_host_rooted`.

### Corroborating record: end_earlier_agent_hosts widens agent-run-delete/f3 takeover window and contradicts EarlierHost docstring

Reviewer record `agent-run-reap/c7` (candidate, log line 11); location:
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1069-1081`.

Reason: proposed_drop / covered by sibling group finding agent-run-delete/f3 (do not duplicate). Verified cross-group
interaction between agent-run-delete/f3 (shut_down_agent_host at direct_agents.rs:2606-2615 discarding
AgentConnection::shutdown's Ok(false) displaced-close bool via .map(drop)) and dc674e3e's kept-connection pattern in
settle_earlier_agent_hosts / end_earlier_agent_hosts (direct_agents.rs:2142-2146, 2344-2358). Because dc674e3e holds
EarlierHost.connection open across close_if and the multi-second sweep_before_direct_restart before calling
shut_down_agent_host, a takeover (take_over) during that widened window returns Ok(false), which shut_down_agent_host
treats as Ok(()). end_earlier_agent_hosts then removes the launch record (line 2356, remove_host_record_best_effort)
while the earlier host stays running — contradicting EarlierHost's doc comment added in dc674e3e
(direct_agents.rs:1073-1076: 'a newcomer takes it over (take_over), which closes this connection and makes the shutdown
over it fail, leaving the host running and the Restart refused'). Not filed as a separate finding because fixing
agent-run-delete/f3 directly resolves this and restores EarlierHost's documented guarantee. could_be_highest: no
(covered by sibling finding agent-run-delete/f3; requires a concurrent takeover of an already-settled earlier host
socket).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-run-delete/f3` (finding), group `agent-run-delete`, findings log line 8
- `agent-run-reap/c7` (candidate, duplicate), group `agent-run-reap`, findings log line 11
