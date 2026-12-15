# `is_notification_head` treats a JSON-RPC response with explicit `"method": null` and `"result"`/`"error"` ahead of `"id"` as a notification

Reviewed commit: 00680fbf304a6073a5015ce868f5a6c771c1636d

## TLDR

If an ACP agent sends an overlong (>4 MiB) JSON-RPC response whose fields include an explicit `"method": null` before
`"params"`/`"result"`/`"error"` and `"id"` after it (a shape DTO-style serializers without null omission can emit),
Farhelm misclassifies the dropped reply as a notification and skips lost-output recovery, leaving startup or `/clear`
waiting until Restart.

## Details

Bucket: `other`. Caveat: requires an external ACP agent serializer that emits explicit `"method": null` ahead of
`"params"`/`"result"`/`"error"` and `"id"` after it on a >4 MiB reply (no shipped ACP agent has been observed emitting
that exact field order; would move to `high` if a supported agent does).

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `is_notification_head` marks `"result"`/`"error"` as notification payload and accepts non-string `"method"`

Reviewer record `clear-recovery-and-status/f3` (finding, log line 9); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3894-3931` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `00680fbf304a6073a5015ce868f5a6c771c1636d` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `other`
- Confidence: `confirmed` (code behavior confirmed; real-agent emission of `"method": null` ahead of
  `"result"`/`"error"` and trailing `"id"` is unverified)
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/farhelm-supervisor/src/direct_agent/acp.rs:3894-3931`, `is_notification_head` scans top-level keys in the
first 512 bytes of an overlong stdout line:

- `"params" | "result" | "error" => { self.payload = true; return Ok(()); }` (`acp.rs:3914-3917`)
- `"method" => self.method = true` (`acp.rs:3918`), followed by `map.next_value::<serde::de::IgnoredAny>()?`
  (`acp.rs:3922`)
- returns `envelope.payload && envelope.method && !envelope.id` (`acp.rs:3930`).

Two bugs combine here:

1. `"method"` does not verify that its value is a JSON string (unlike `on_line` at `acp.rs:3966`, which checks
   `message.get("method").and_then(Value::as_str)`), so `"method": null` sets `self.method = true`.
2. `"result"` and `"error"` are response payload keys, never notification keys, yet they set `self.payload = true` and
   stop scanning before any trailing `"id"`.

Both `{"jsonrpc":"2.0","method":null,"result":{"sessionId":"s1","pad":"...` and
`{"jsonrpc":"2.0","method":null,"params":null,"result":{...},"id":3}` therefore return `true` from
`is_notification_head`, contradicting `acp.rs:3893` ("an answer has no `method` and never reads as one") and
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-2G0T3`. Because `AcpDriver::on_dropped` (`acp.rs:4294`)
skips `self.on_gap` when `is_notification_head` returns `true`, the dropped reply triggers no recovery and wedges
startup or `/clear`.

How to verify: unit test calling `is_notification_head` on `br#"{"jsonrpc":"2.0","method":null,"result":{"x":"#` and
`br#"{"jsonrpc":"2.0","method":null,"params":null,"result":{"x":"#` observes `true` instead of `false`.

Fix: in `is_notification_head`'s `visit_map`: (1) on `"result" | "error"`, return `Ok(())` without setting
`self.payload = true` (a message carrying `result` or `error` is never a notification); (2) on `"method"`, read the
value with a string/null-aware visitor and set `self.method = true` only when the value is a JSON string.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `clear-recovery-and-status/f3` (finding), group `clear-recovery-and-status`, findings log line 9
