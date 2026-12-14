# fit_event chunk size omits JSON envelope headroom, letting 6x-escaped events exceed MAX_EVENT_BYTES

Reviewed commit: 3702ae5e50ae4ba90f539682b86c86b84cdd9a7a

## TLDR

Text, thought, notice, or prompt events heavy in control characters that expand 6x in JSON can slightly exceed the
per-event byte cap after `fit_event` chunks them, causing those events to be dropped when restoring a checkpoint.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### fit_event chunk size omits JSON envelope headroom, so 6x-escaped text/thought/notice/prompt events exceed MAX_EVENT_BYTES and are dropped on checkpoint restore

Reviewer record `perm-replay-restart/f1` (finding, log line 2); location:
`crates/farhelm-supervisor/src/direct_agent/transcript.rs:241`.

Reviewed commit: 3702ae5e50ae4ba90f539682b86c86b84cdd9a7a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none Caveats: Triggering this requires a text delta, thought delta, notice, or replayed prompt
containing ~21,838+ raw bytes of characters that JSON-escape to 6 bytes (control characters U+0000..U+001F), e.g., an
agent emitting binary/control-heavy output in a single AssistantTextDelta or ThoughtDelta. TLDR: On a supervisor
restart, a long reply, thought, notice, or replayed prompt containing heavy control characters can be dropped from the
transcript and replaced with an unreadable-transcript warning instead of surviving the checkpoint. Details: In
crates/farhelm-supervisor/src/direct_agent/transcript.rs:241, `fit_event` computes `let chunk = MAX_EVENT_BYTES / 6;`
(`131072 / 6 = 21845`), with the comment
`JSON can escape a byte into six, so a chunk of a sixth of the bound always fits.` That leaves only 2 bytes
(`131072 - 21845 * 6 = 2`) for the JSON envelope, whereas the envelopes for the variants that use `chunk` are 29-47
bytes (`{"t":"assistant_text_delta","text":""}` is 38 bytes; `{"t":"thought_delta","text":""}` is 31 bytes;
`{"t":"user_prompt","text":""}` is 29 bytes; `{"t":"notice","kind":"checkout_prep","text":""}` is 47 bytes).

Consequently:

- For `AssistantTextDelta` and `ThoughtDelta` (lines 243-248), any message with >= 21,845 raw bytes of 6x-escaped
  control characters is split into chunks of 21,845 raw bytes, each encoding to 131,108 bytes (or 131,101 bytes) >
  `MAX_EVENT_BYTES` (131,072).
- For `Notice` and `UserPrompt` (lines 249-258), a message with 21,838..=21,845 raw bytes of 6x-escaped characters
  encodes to 131,075..=131,117 bytes > `MAX_EVENT_BYTES`, yet `clamp_text(&text, chunk)` returns it unchanged because
  `text.len() <= 21845`.

In commit 3702ae5e50ae4ba90f539682b86c86b84cdd9a7a, `cut_to_fit` (transcript.rs:321-330) returns `true` for all four
variants, and `restore_events` (checkpoint.rs:519-529) rejects any event where
`cut_to_fit(part) && encoded_len(part) > MAX_EVENT_BYTES`, replacing it with the unreadable-transcript notice. Because
re-running `fit_event` on restore reproduces the exact same oversized chunks, every such event written by this
supervisor is discarded on supervisor restart, violating R-PS4ZX and R-HADPJ (and breaking the doc invariant in
transcript.rs:8-14 that every event returned by `fit_event` encodes to at most `MAX_EVENT_BYTES`).

Verification: Call `fit_event(DirectAgentOutput::AssistantTextDelta { text: "\u{1}".repeat(25 * 1024) })` or
`fit_event(DirectAgentOutput::Notice { kind: NoticeKind::Warning, text: "\u{1}".repeat(21_845) })` and assert
`encoded_len(&part) <= MAX_EVENT_BYTES`, then round-trip through `checkpoint::encode`/`decode`.

Fix: Subtract JSON envelope headroom before dividing by 6 (e.g. `let chunk = (MAX_EVENT_BYTES - 1024) / 6;`, matching
`CUT_MARKER_ROOM` in `cut_tool_event`), and add a unit test in `transcript.rs` asserting
`encoded_len <= MAX_EVENT_BYTES` for control-character-filled `AssistantTextDelta`, `ThoughtDelta`, `Notice`, and
`UserPrompt`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-replay-restart/f1` (finding), group `perm-replay-restart`, findings log line 2
