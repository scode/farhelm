# Lines::feed re-buffers and can accept trailing JSON objects from discarded overlong stdout lines

Reviewed commit: eb65f30ac97ace103892d916d4adaabb1ef9858b

## TLDR

When a directly integrated agent writes an oversized stdout line (over 4 MiB) across multiple output chunks, Farhelm
warns that it ignored the message but then keeps re-buffering later chunks of that same line (bloating checkpoints) and
can mistakenly parse a trailing chunk as a real protocol message if it forms a JSON object before the newline.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related / `possible_cover`: `trailing-clear-oversize-reply.md` (`plans/queue/direct-agent-clear-recovery.md` PR 02) and
`trailing-acp-overlong-tool-call-dropped.md` touch overlong stdout lines, but neither addresses `Lines::feed`
overloading `self.skipping` to re-buffer and accept trailing JSON objects from discarded overlong lines.

### Lines::feed re-buffers and can accept trailing JSON objects from discarded overlong stdout lines

Reviewer record `direct-agent-startup-replay/f3` (finding, log line 10); location:
`crates/farhelm-supervisor/src/direct_agent/runtime.rs:345-383`.

Reviewed commit: eb65f30ac97ace103892d916d4adaabb1ef9858b (pre-existing from 5d78ce0a6; audited via
2edae8919d8d5d7e5679c50de75c21ea24de4872 and direct-agent-test-gaps cross-group check) Suggested bucket: other
Confidence: confirmed proposed_drop: none possible_cover: surfaced from direct-agent-test-gaps cross-group check TLDR:
When a directly integrated agent writes an oversized stdout line (over 4 MiB) across multiple output chunks, Farhelm
warns that it ignored the message but then keeps re-buffering later chunks of that same line (bloating checkpoints) and
can mistakenly parse a trailing chunk as a real protocol message if it forms a JSON object before the newline. Details:
At eb65f30ac97ace103892d916d4adaabb1ef9858b, Lines (crates/farhelm-supervisor/src/direct_agent/runtime.rs:303-384) uses
a single `skipping: bool` flag for two distinct states: (1) recovering after an output gap (`Core::on_gap`,
runtime.rs:944-947), where the next bytes after the gap might begin at a clean JSON object boundary, and (2) discarding
the remainder of an overlong line past MAX_PARTIAL = 4 MiB (runtime.rs:371-375). In `Lines::feed` with
`whole_json == true` (used for stdout at runtime.rs:856): when an overlong line exceeds 4 MiB across chunks without a
newline, lines 371-375 increment `overlong`, clear `self.partial`, and set `self.skipping = true`. On every subsequent
chunk before `\n`, the `else if whole_json && self.partial.len() + rest.len() <= max` branch (lines 378-382)
re-accumulates the skipped bytes into `self.partial` (up to 4 MiB, clearing and restarting again if another 4 MiB
arrives without `\n`). When `\n` finally arrives (lines 345-356), `if is_whole_json_object(&line) { lines.push(line); }`
delivers the trailing slice of the discarded overlong line to `on_stdout_line` as a protocol message whenever that
chunk-aligned suffix happens to be a valid JSON object (for example, a >4 MiB line ending with `{...}\n` after a 4 MiB
chunk boundary). In addition, any checkpoint taken mid-overlong-line serializes up to 4 MiB of skipped bytes in
`stdout_partial` (~5.33 MiB base64 in a 12 MiB budget). Note: `#5541`'s `on_stream_closed` path is unaffected when EOF
cuts off an overlong line because `Lines::has_last_line` and `Lines::finish` (runtime.rs:388-397) both require
`!self.skipping`. How to verify: Unit test feeding `Lines::default().feed(..., MAX_PARTIAL, &mut overlong, true)` a 4
MiB+1 chunk with no newline, then a second chunk `b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n"`; observe
`overlong == 1` yet the second chunk is returned in `lines`. Fix: Distinguish gap recovery from overlong-line skipping
(e.g., an enum `enum Skipping { None, AfterGap, Overlong }`, or a separate bool), only re-buffering and checking
`is_whole_json_object` in `AfterGap` while unconditionally discarding bytes until `\n` in `Overlong`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-startup-replay/f3` (finding), group `direct-agent-startup-replay`, findings log line 10
