# `HostsPanel` keeps `failure_target` armed after a host settles into non-Connected states on the same incarnation

Reviewed commit: bdf254af009597b0c2083024a7f35de2eb3d1864

## TLDR

If you open a host's connection error from the attention list and leave Hosts open with Details off, and the host then
settles into another non-connected state (such as Identity unverified, Identity mismatch, Duplicate, Owned by another
helm, Suspended, or Stopped), a later unrelated connection failure on that same host automatically expands even though
the original failure already ended.

## Details

Bucket: `other` (stale one-host disclosure flag can auto-expand an unrelated later connection error while Hosts stays
open; no security or data-loss impact). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `HostsPanel::follow_runs` checks only `incarnation` and `Connected`

Reviewer record `gui-session-pane-and-host-error/f2` (finding, log line 2; backend incarnation semantics corroborated by
neighboring group `host-connection-backend`, candidate `c6` at log line 8); location:
`crates/gui/farhelm-gui/src/hosts.rs:316-330`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `bdf254af009597b0c2083024a7f35de2eb3d1864`,
  `#5735`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

Under `CONTRACT/hosts-connection.md` (`R-FNM4N`), a host's last connection failure ends when the connection succeeds,
the host settles in another state (a new failure, a refusal, version skew, Suspended, or Stopped), or the target or
connection changes. In `crates/farhelm-helm/src/manager.rs:7135-7176`, when a host moves from `Unreachable`/`Connecting`
(`client: None`) to a settled non-connected state other than `VersionSkew` (`IdentityUnverified`, `IdentityMismatch`,
`Duplicate`, `OwnedElsewhere`, `Suspended`, `Stopped`, `Retired`), `publish_refresh` clears `status.connection_failure`
to `None` while intentionally leaving `status.incarnation` unchanged (`incarnation` is a connection/skew claim token,
not a general phase counter).

`HostsPanel::follow_runs` (`crates/gui/farhelm-gui/src/hosts.rs:316-330`) clears `runs.failure_target` only when the
host disappears, `host.incarnation != incarnation`, or `matches!(host.state, HostStateView::Connected { .. })`:

```rust
host.incarnation == incarnation
    && !matches!(host.state, HostStateView::Connected { .. })
```

Because `incarnation` does not change across those settled states, `runs.failure_target` stays
`Some((id, incarnation))`. If the host later hits a new connection failure (for example, `IdentityUnverified`
automatically re-probes every 45 seconds per `R-DRFP1`, or the user clicks Retry on
`IdentityMismatch`/`Duplicate`/`Retired` and hits a transport error), `HostsPanel::row` (`hosts.rs:576, 1043`) sees
`chosen == true` and automatically discloses the new failure with the Details switch off. The comment at
`hosts.rs:314-315` notes that keeping `failure_target` without `connection_failure` was meant specifically for a retry
after a restored `SignInNeeded` wait (`SignInNeeded` -> `Connecting` -> `SignInNeeded`).

Fix: in `HostsPanel::follow_runs` (`hosts.rs:323-325`), retain `runs.failure_target` only while
`host.incarnation == incarnation && (host.connection_failure.is_some() || matches!(host.state, HostStateView::Connecting { .. } | HostStateView::SignInNeeded))`.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-session-pane-and-host-error/f2` (finding), group `gui-session-pane-and-host-error`, findings log line 2
