# Queued bulk Restart/Replace targets and hidden rows bypass live frozen-environment checks

Reviewed commit: a4b0846de0c0386f31c9cfd58d6a2f8679cbd02e

## TLDR

If a disposable environment suspends, stops, or begins changing while a second marked session is waiting in its per-host
bulk Restart/Replace queue, the waiting session is not excluded with the frozen-environment message (sending a doomed
request or showing a misleading busy message), and a row temporarily hidden from the listing misses the live host check.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Queued bulk Restart/Replace targets bypass frozen-environment exclusion and hidden rows bypass live environment checks

Reviewer record `bulk-replace/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/session_list/bulk.rs:709-725`.

Reviewed commit: a4b0846de0c0386f31c9cfd58d6a2f8679cbd02e Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: If a disposable environment suspends, stops, or begins changing while a second marked
session is waiting in its per-host bulk Restart/Replace queue, the waiting session is not excluded with the
frozen-environment message (it either sends a request to the stopped/suspended environment or shows a misleading busy
message). Also, if a row is temporarily hidden from the listing before a click arrives, the live environment check
misses its host's state. Details:

1. Queued rows in `advance` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1096-1125`):
   - Commit `a4b0846de0` added live `start_refusal` checks at press time in `bulk_start` (`bulk.rs:1222-1226`),
     excluding `Suspended`, `Stopped`, `TensorlakeChanging`, and `Deleting` environments with `deleting.help` or
     `ENVIRONMENT_FROZEN`.
   - However, once a batch queues two or more sessions on the same disposable environment host, each subsequent row
     waits in `advance`. When its turn arrives:
     - `menu::refused` (`menu.rs:797-803`) calls `environment::held` (`environment.rs:358-368`), which only checks
       `HostStateView::TensorlakeChanging | HostStateView::Deleting` — NOT `Suspended` or `Stopped`.
     - `Queued::changed_since_press` (`bulk.rs:709-725`) checks only
       `row.host != start.host || !startable(row) || How::of(row, start.skipped) != Ok(start.how)` — it never checks
       `start_refusal` / `environment.frozen()`.
     - Consequently, if the environment becomes `Suspended` or `Stopped` while the second row waits, `advance` still
       sends the Restart/Replace HTTP request to the helm (doomed to fail with a host-unreachable error instead of being
       skipped locally with `ENVIRONMENT_FROZEN`). And if the environment enters `TensorlakeChanging`, `menu::refused`
       catches it and `not_started` (`bulk.rs:170-176`) falls back to
       `"not started, another operation was in progress. Try again."` instead of `ENVIRONMENT_FROZEN`.
2. Hidden rows in `bulk_start` (`bulk.rs:1222-1224`):
   - `super::environment::of_key(key, cx)` (`environment.rs:255-258`) looks up `collections.get::<SessionRow>(key)?`
     first, returning `None` if the row is absent from `collections` (filtered out or omitted from a partial listing)
     even though `target.host` is already known on `StartTarget` and `HostView::key(target.host)` is still present in
     `collections`.
   - If a row drawn in a connected environment leaves `collections` and its environment becomes
     `Suspended`/`Stopped`/`TensorlakeChanging`/`Deleting` before the click arrives, `of_key` returns `None` and misses
     the live environment refusal.

No data loss occurs because a suspended/stopped environment has no connected supervisor and a deleting environment seals
its supervisor, so the helm refuses the request. Hence bucket `other`.

How to verify: Inspect `bulk_start` (`bulk.rs:1222-1226`), `Queued::changed_since_press` (`bulk.rs:709-725`), `advance`
(`bulk.rs:1096-1125`), `environment::of_key` (`environment.rs:255-258`), and `environment::held`
(`environment.rs:358-368`).

Fix: Look up the environment by `target.host` (a small `environment::of_host(host, cx)` helper using
`HostView::key(host)`) so hidden rows still see live environment state, and check `start_refusal` for `Queued::Start`
targets inside `advance` before `menu::refused` (leaving the `start_refusal` reason directly).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `bulk-replace/f2` (finding), group `bulk-replace`, findings log line 2
