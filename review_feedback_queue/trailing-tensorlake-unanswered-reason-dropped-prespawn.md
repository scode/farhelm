# Tensorlake unanswered status reason is dropped from `ConnectionFailure` detail when dial fails pre-spawn

Reviewed commit: 37356c9d914136972457da41bb29c04504a426c7

## TLDR

When a Tensorlake sandbox's status check cannot reach the API and the fallback SSH dial fails before starting SSH (for
example, the `ssh` executable cannot be spawned), the connection diagnostic shown in Hosts and Copy omits the Tensorlake
status-check failure reason.

## Details

Bucket: `other` (narrow diagnostic omission when both Tensorlake status lookup fails and local `ssh` spawn fails; no
security or data-loss impact, and the public `last_error` still carries the reason). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `EnvironmentGate::Dial { unanswered: Some(reason) }` updates `error` but leaves pre-spawn `diagnostic` untouched

Reviewer record `host-connection-backend/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/manager.rs:5535-5546,5766-5785`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `37356c9d914136972457da41bb29c04504a426c7`,
  `#5734`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

Under `R-Z8CBT` (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`) and `R-3RFY3`
(`crates/farhelm-helm/src/environment/CONTRACT.md`), when Tensorlake cannot answer a status lookup, the actor dials
anyway and adds the API error reason to a failed dial's text.

In `crates/farhelm-helm/src/manager.rs:5768-5782` (`HostActor::attempt`), the
`EnvironmentGate::Dial { unanswered: Some(reason) }` arm appends `peer_text(&reason)` only to `error`, leaving
`diagnostic` unchanged:

```rust
AttemptOutcome::Failed {
    cause,
    error,
    diagnostic,
} => AttemptOutcome::Failed {
    cause,
    diagnostic,
    error: format!("{error} ({})", peer_text(&reason)),
},
```

When `self.dial(row, progress)` fails at `cmd.spawn()` inside `SystemTransport::connect`
(`crates/farhelm-helm/src/transport.rs:392-398`), `transport.connect` returns an `Err` wrapping a `CommandFailure`
(`dial_command(&lowered, false, None, &[])`), and `progress.ssh` stays `None`. `failure()` (`manager.rs:7520-7525`) sets
`diagnostic: Some(cmd.into_view())`. Back in `deadlined_attempt` (`manager.rs:5535-5546`), `progress.ssh` is `None` and
`diagnostic` is already `Some`, so neither branch updates `diagnostic` with the appended `reason`. By contrast, if `ssh`
spawned (`progress.ssh` is `Some`), `deadlined_attempt` rebuilds `diagnostic` from
`format!("{} · {error}", command.detail())`, and if `transport.connect` failed without a `CommandFailure`,
`else if diagnostic.is_none()` builds `failure_summary(..., error)` — both of which include `({reason})`.

Fix: in `HostActor::attempt`'s `EnvironmentGate::Dial { unanswered: Some(reason) }` arm, when `diagnostic` is
`Some(mut view)`, append `format!(" · {}", peer_text(&reason))` (or `format!(" ({})", peer_text(&reason))`) to
`view.detail` so pre-spawn command failures carry the unanswered Tensorlake API context just like post-spawn failures.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-connection-backend/f2` (finding), group `host-connection-backend`, findings log line 2
