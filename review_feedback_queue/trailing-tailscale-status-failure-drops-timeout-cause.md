# Tailscale `status_failure` drops timeout or I/O cause when a wrapper exits leaving a pipe open

Reviewed commit: 37356c9d914136972457da41bb29c04504a426c7

## TLDR

When a local Tailscale CLI wrapper prints a line and exits while a descendant process keeps stdout or stderr open until
the 10-second timeout expires, the diagnostic shown in Hosts and Copy omits the timeout reason and can look like an
ordinary exit 0.

## Details

Bucket: `other` (diagnostic omission on a timeout/pipe-read edge case; the public error still reports the timeout and
there is no security or data-loss impact). From the trailing review of
`0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `status_failure` skips `with_cause(&reason)` whenever `exit` and `unparsed_stdout` are `Some` and output is non-empty

Reviewer record `host-connection-backend/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/ssh/tailscale.rs:479-509`.

- Reviewed commit: `274581c8466adfc168f352c382fb289a0ff925d4` (group commit `37356c9d914136972457da41bb29c04504a426c7`,
  `#5734`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `crates/farhelm-helm/src/ssh/tailscale.rs:417-443` (`resolve_peer`), `run` uses `tokio::try_join!` over
`out.read_to_end`, `err.read_to_end`, and `child.wait()`, setting `exit = Some(status)` as soon as the child exits even
if a descendant keeps a pipe open until `STATUS_TIMEOUT` fires (a scenario the comment at line 418 explicitly notes).

When `STATUS_TIMEOUT` expires (or a pipe read hits an I/O error after the child exits), `resolve()` returns
`Err("Tailscale took too long to answer. Check that it is running and retry.")` while `exit` is `Some(status)` and
`unparsed_stdout` is `Some(...)`. `status_failure()` at lines 500–507 then decides whether to append `reason`:

```rust
let failure = if exit.is_none()
    || unparsed_stdout.is_none()
    || (stderr.trim_ascii().is_empty() && stdout.trim_ascii().is_empty())
{
    failure.with_cause(&reason)
} else {
    failure
};
```

Because `exit` is `Some(...)`, `unparsed_stdout` is `Some(...)`, and the wrapper printed non-empty output to stderr or
stdout, `failure.with_cause(&reason)` is skipped. `ConnectionFailure::detail` then shows
`Reading Tailscale status · SSH started: no · Command: tailscale status --json · Exit status: 0 · stderr: "..."` with no
mention that the command timed out or hit a pipe read error.

Fix: track whether `run` itself failed (timeout or spawn/wait/read I/O error) separately from a `serde_json::from_slice`
parse failure, and always call `failure.with_cause(&reason)` unless `run` completed cleanly and failed only at JSON
parsing with non-empty filtered stdout or stderr.

### Provenance

Trailing code review of `0acd7fe23bd78474a03fca8b0b394ad91f22c00f..274581c8466adfc168f352c382fb289a0ff925d4` (run
`4def9ebb-0c4c-435f-8dda-a0c970d9c7b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `host-connection-backend/f1` (finding), group `host-connection-backend`, findings log line 1
