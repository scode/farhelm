# After a power loss, startup cleans up terminal tabs one by one and the desktop app can give up

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the machine loses power or is forced off with several terminal tabs open, the next start of Farhelm's background
service spends about 3 seconds per tab, one after another, before it answers anyone. With roughly seven or more tabs
that is longer than the desktop app waits, so the app reports a failure and does not open. Opening it again should work.
A remote host stays offline for up to about a minute longer.

## Details

Bucket: `high`. The desktop app refuses to open after a crash or power loss with about seven tabs open: severe but rare.
A second launch clears it and nothing is lost. If that recovery is judged enough, other fits.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-1/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-4445Z accepts that each stale socket costs the refusal window twice, but does not say
that the costs add up. R-S9BVK says that the records, the scan and the endings run at once, and accepts only that work
is dropped at 60 s.

All of this is from source, and the totals are sums of the named waits, not measurements.

- Leftovers: a terminal host removes its socket file on Shutdown and on SIGTERM (crates/terminal-host/SPEC.md,
  "Ending"), so an orderly reboot in which the hosts get SIGTERM and time to act leaves none. A power loss, kernel
  panic, forced power-off or SIGKILL leaves every socket file and every tab's launch record.
- The reload finds each such tab gone and drops it, keeping its record. The reclaim then settles every such record as
  DroppedTab (host_reclaim.rs, reclaimable_records), one task per record, all spawned at once. Each task ends in
  reclaim_record -> self.remove_ended_socket (host_reclaim.rs:748), and remove_ended_socket takes the spawn lock
  host_scan EXCLUSIVELY for the whole removal (service/core/host_launch.rs:866-869). The removal takes at least the
  refusal window, 3 s (hosts/registry.rs, GoneHost::remove_socket: "Takes at least the refusal window";
  hosts/client.rs:158). So the removals run one at a time: 3 s times the number of tabs. The orphan scan holds the same
  lock for its own scan and removals (host_reclaim.rs:791), about 6 s when it has stale agent sockets to look at. The
  scan's own removals, by contrast, run together under one hold of the lock.
- The code and spec assume otherwise: ORPHAN_RECLAIM_BUDGET's docs say "everything runs at once, so this bounds the
  slowest item, not their sum" (host_reclaim.rs:174-176), and host_handover/CONTRACT.md R-S9BVK says "records, the scan
  and the endings run at once". settle_tab in host_tabs.rs makes the same promise for the reload and does keep it.
- All of this is before the bind: serve awaits the reclaim (core.rs:8864-8868) and binds after it.
- Estimated start with up to 16 stale sockets and T tabs, waits only: constructor reload 3 s scan + 3 s settle; serve's
  second reload settles the same records again, 3 s; reclaim 6 s + 3T s. That is 15 + 3T seconds, so 36 s at T = 7. The
  reclaim is cut at 60 s (R-S9BVK), so the start tops out near 70 s, and what is left waits for the next start. With no
  agent terminal host's socket left the constant is about 12 s and T = 8.
- The desktop app waits MANAGED_SUPERVISOR_SERVING_WAIT = STATE_DIR_CLAIM_WAIT (10 s + 10 s, core.rs:17637 and 17672) +
  15 s = 35 s for the supervisor it spawned, then fails startup with "the managed local supervisor did not start serving
  within 35 seconds" (crates/farhelm-desktop/src/lib.rs:690-694, 1485, 1535-1540). The child is detached and not
  stopped. A second launch finds the app's own supervisor, waits up to 35 s more for it and reuses it
  (plan_local_supervisor, wait_first), so it recovers.
- The scan's part alone also grows with the count: 16 sockets at a time (R-SSKFZ), 3 s per batch.

How to verify: read the three functions named above, or time a supervisor start over a state directory with several
killed tab hosts. Existing coverage: an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart
(crates/farhelm/tests/e2e/host_reclaim.rs) kills one tab host only, so it cannot see the serialization.

Fix: settle the records at once, then remove all their sockets together under one exclusive hold of host_scan, using
remove_ended_socket_file, as scan_for_orphans does for its own.

Confidence: confirmed for the serialization and for the order before the bind; the totals are sums of the named waits,
not measurements.

Possible cover: host_handover/INTERNALS.md R-4445Z ("each stale socket costs the refusal window twice") accepts the
per-socket cost but does not say the costs add up, and R-S9BVK says the work runs at once.
