# prompt_parts does not strip a CRLF separator after a folded instruction, adding a blank leading prompt row

Reviewed commit: 8ed204b2ee85179eb357104fcd09b6d8ac5b5692

## TLDR

When a user's prompt has CRLF text immediately after a folded voice instruction, the transcript renders an extra blank
line at the top of the prompt band instead of starting the user's text flush on the first row.

## Details

Bucket: `other` (visual formatting defect only; does not lose or mislink text).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `prompt_parts` strips `'\n'` but not `"\r\n"`

Reviewer record `voice-prompt-folding/f1` (finding, log line 9); location:
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2039` at `8ed204b2` (`transcript.rs:2051-2055` at `47a0a6f8`).

- Reviewed commit: `8ed204b2ee85179eb357104fcd09b6d8ac5b5692` (still present at
  `47a0a6f85288a3a81cad91b8d58f3862e950823b`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only.

In `prompt_parts` (`transcript.rs:2051-2055` at `47a0a6f8`), after slicing a stretch following a folded instruction
(`start > 0`), the code runs:

```rust
let mut part = &text[start..range.start];
if start > 0 {
    part = part.strip_prefix('\n').unwrap_or(part);
}
```

If text pasted after the instruction begins with `"\r\n"` (for example `"Listen\r\nmy follow-up"` with
`instruction: Some(0..6)`), `strip_prefix('\n')` does not match, so `part` stays `"\r\nmy follow-up"`.
`Transcript::laid_out` passes `part` through `prompt_lines` -> `farhelm_proto::direct_agent::layout_lines`
(`crates/farhelm-proto/src/direct_agent.rs:1152-1165`), which splits on `'\n'` and strips `'\r'`, returning
`["", "my follow-up"]`. That inserts an empty leading prompt row carrying the `›` mark above `"my follow-up"`,
inconsistent with `"Listen\nmy follow-up"` (which starts flush) and `"my note\r\nListen"` (where `layout_lines` strips
the trailing `"\r\n"` before the instruction).

Fix: Strip `"\r\n"` before falling back to `'\n'`:
`part = part.strip_prefix("\r\n").or_else(|| part.strip_prefix('\n')).unwrap_or(part);`. A bare `'\r'` not followed by
`'\n'` remains intact so its `<U+000D>` escape stays visible per `recording_boundary_keeps_a_bare_carriage_return`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prompt-folding/f1` (finding), group `voice-prompt-folding`, findings log line 9
