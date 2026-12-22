# waiting_prompt hardcodes constant ElementId "recording" across simultaneous queued/sending voice prompts

Reviewed commit: 8ed204b2ee85179eb357104fcd09b6d8ac5b5692

## TLDR

When two or more voice-only prompts are queued or sending at the same time, every such row renders an inner element with
the exact same static GPUI element ID (`"recording"`), colliding on element identity within the same frame.

## Details

Bucket: `other` (element-ID invariant violation under `R-SAMRN` when two or more lone-recording prompts wait
simultaneously).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::waiting_prompt` constructs `HostSentence::new("recording")`

Reviewer record `voice-prompt-folding/f2` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:6753-6765` at `8ed204b2` (`view.rs:6909-6920` at `47a0a6f8`).

- Reviewed commit: `8ed204b2ee85179eb357104fcd09b6d8ac5b5692` (still present at
  `47a0a6f85288a3a81cad91b8d58f3862e950823b`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Triggered only when two or more lone-recording prompts wait (`queued` or `sending…`) simultaneously.

In `DirectAgentView::local_rows` (`view.rs:6786-6827` at `8ed204b2`), each held prompt passes
`ElementId::NamedInteger(HELD_ID.into(), held.id)` and each in-flight prompt passes
`ElementId::NamedInteger(SENDING_ID.into(), in_flight.label_id)` to `waiting_prompt`. Inside `waiting_prompt`
(`view.rs:6909-6920` at `47a0a6f8`), the outer `div` uses `id`, while the inner `HostSentence` uses a constant string
literal ID:

```rust
let title = recording_label(HostSentence::new("recording"), path, recording.duration_ms);
```

Both the uncut path (`HostSentence::render`: `div().id(self.id)`) and the truncated path (`HostSentence::folded_title`:
`div().id(self.id.clone())`) mount an element with `ElementId::Name("recording")` in the same frame. With two or more
waiting lone-recording prompts, multiple elements collide on `"recording"`, violating `R-SAMRN` in
`crates/gui/farhelm-gui/INTERNALS.md` (element IDs must be `(component, domain id)` pairs, never derived from indices)
and `HostSentence`'s contract (`host_text.rs`).

Fix: Derive a distinct per-row inner `ElementId` from the caller's domain `id` (for example `(id.clone(), "recording")`
or a separate domain-keyed inner ID) instead of constant `"recording"`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-prompt-folding/f2` (finding), group `voice-prompt-folding`, findings log line 14
