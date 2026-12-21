# SSH host registration/retargeting and unaliased environment registration omit environment display names from collision checks

Reviewed commit: 237c202e2810704163df6c056e5676c0f3926668

## TLDR

Adding or retargeting an SSH host whose destination matches an unaliased sandbox or container's resource name (or
registering an unaliased environment whose resource name matches an existing host's display name or alias) succeeds
instead of refusing the duplicate name, leaving two hosts with the same registry display name. If both are visible to
agents, agent commands targeting that host name fail as ambiguous.

## Details

Bucket: `other` (`resolve_host` fails closed with `ErrorKind::Conflict` on duplicate display names and excludes
`is_session_owned` rows, so no wrong host is targeted). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### SSH host registration/retargeting and unaliased environment registration omit environment display names from collision checks

Reviewer record `disposable-labels-and-sidebar/f1` (finding, log line 6); location:
`crates/farhelm-helm/src/store.rs:2820`.

Revised from Turn 1 to fix line-number attribution (`store.rs:8604` is `register_probed_ssh_host`, not
`ensure_ssh_hosts`; `ensure_ssh_hosts` is at `store.rs:8731`).

Reviewed commit: 237c202e2810704163df6c056e5676c0f3926668 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none (R-4V6T5 in crates/farhelm-helm/src/manager/CONTRACT.md was edited in this commit to match the
narrower check without explicitly accepting environment-name collisions; R-SD8RV promises display-name uniqueness)

TLDR: Adding or retargeting an SSH host whose destination matches an unaliased sandbox or container's resource name (or
registering an unaliased environment whose resource name matches an existing host's display name or alias) succeeds
instead of refusing the duplicate name, leaving two hosts with the same registry display name. If both are visible to
agents (for example, a standalone Tensorlake sandbox whose alias was cleared and an ordinary SSH host), agent commands
targeting that host name fail as ambiguous.

Details:

- Commit 237c202e2810704163df6c056e5676c0f3926668 formalized in `crates/farhelm-helm/src/aggregate.rs:121-137` and
  `R-PBV73` (`crates/farhelm-helm/src/manager/CONTRACT.md:60-61`) that unaliased `HostKind::Podman` and
  `HostKind::Tensorlake` hosts derive their registry display name from their `tensorlake_sandbox` (`environment_name`)
  column rather than their `destination` column (`<name>@<name>.sandbox.tensorlake.ai` or `podman:<name>`).
- However, `alias_collision` (`crates/farhelm-helm/src/store.rs:2820-2860`), called when registering or retargeting an
  SSH host (`add_ssh_host_with_mode` at line 8095, `register_probed_ssh_host` at line 8604, `ensure_ssh_hosts` at line
  8731, and `update_ssh_destination_changed` at line 8938), only checks rows with `alias IS NOT NULL` and the unaliased
  local row (`kind = 'local' AND alias IS NULL`). Its comment and the updated `R-4V6T5` detail
  (`crates/farhelm-helm/src/manager/CONTRACT.md:191-198`) assume the `hosts_ssh_destination` unique index covers all
  other derived display names, but that index compares `destination` (`podman:<name>` or `<name>@...`), not
  `tensorlake_sandbox` (`<name>`).
- Similarly, `new_entry_conflict` (`crates/farhelm-helm/src/store.rs:2754-2797`), used by `register_tensorlake`
  (`store.rs:8212`) and `register_container` (`crates/farhelm-helm/src/store/podman.rs:693`), checks
  `existing.as_deref() == Some(destination)` and `entry.alias() == Some(name.as_str())`, so when an environment is
  registered without an alias (`entry.alias() == None`), its derived display name (`tensorlake_sandbox`) is never
  checked against existing hosts' aliases or derived display names.
- Consequence is `other` (not `highest`): `resolve_host` (`crates/farhelm-helm/src/agent_requests.rs:1858-1899`) fails
  closed with `ErrorKind::Conflict` on duplicate display names and excludes `is_session_owned` rows, so no wrong host is
  targeted and no data/credential loss occurs.
- How to verify: in `crates/farhelm-helm/src/store.rs`, register an unaliased Tensorlake or Podman host with
  `sandbox = "owned"` (destination `route@owned.sandbox.tensorlake.ai` or `podman:owned`), then call
  `store.add_ssh_host("owned", None, None)` or retarget an unaliased SSH host to `"owned"`; both succeed despite
  `update_alias(local, Some("owned"))` refusing with `AliasTaken("owned")`. Conversely, alias the local host to
  `"owned"` and call `register_session_sandbox` with `sandbox = "owned"` and `entry = Default::default()`; it succeeds.
- Fix: extend `alias_collision` to also check unaliased environment rows
  (`tensorlake_sandbox IS NOT NULL AND alias IS NULL`), have `new_entry_conflict` compare the new entry's effective
  display name (alias or environment resource name when unaliased) against existing hosts' display names, and update
  `R-4V6T5` in `crates/farhelm-helm/src/manager/CONTRACT.md` to match.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `disposable-labels-and-sidebar/f1` (finding), group `disposable-labels-and-sidebar`, findings log line 6
