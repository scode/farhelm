# AcpDriver::restore deduplicates state.meta.modes with O(N^2) Vec::contains before SessionMeta::validate() bounds the list length

Reviewed commit: 89ecc192629167c54e252c29a88b9ea44b4f256a

## TLDR

Restoring a corrupt or crafted direct-agent checkpoint containing a huge list of mode entries causes quadratic CPU work
before the mode list's size limit is checked, stalling the supervisor's blocking worker pool.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### AcpDriver::restore deduplicates state.meta.modes with O(N^2) Vec::contains before SessionMeta::validate() bounds the list length

Reviewer record `direct-agent-runtime-hardening/f4` (finding, log line 6); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:1138`.

Reviewed commit: 89ecc192629167c54e252c29a88b9ea44b4f256a Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Restoring a corrupt or crafted direct-agent checkpoint containing a huge list of mode
entries causes quadratic CPU work before the mode list's size limit is checked, stalling the supervisor's blocking
worker pool. Details: In `crates/farhelm-supervisor/src/direct_agent/acp.rs:1138-1145`, commit
89ecc192629167c54e252c29a88b9ea44b4f256a added duplicate-mode stripping during `AcpDriver::restore`:

```rust
let mut seen = Vec::new();
state.meta.modes.retain(|mode| {
    let new = !seen.contains(&mode.id);
    if new {
        seen.push(mode.id.clone());
    }
    new
});
```

Unlike `opening_modes()` (`acp.rs:1988-2000`), which chains `.take(MAX_KEPT_LIST)` so `seen.len()` never exceeds 64,
`restore()` runs this `Vec::contains` loop over the entire untrusted `state.meta.modes` vector _before_
`DirectAgentOutput::SessionMetaUpdated(state.meta.clone()).validate()` runs at `acp.rs:1257-1262` (which enforces
`DIRECT_AGENT_MAX_LIST = 512` and resets `state.meta` to default when exceeded).

Because a checkpoint blob can be up to `MAX_CHECKPOINT` (16 MiB, `checkpoint.rs:327`), an untrusted checkpoint (which
`R-HADPJ` and `checkpoint.rs:54-64` explicitly treat as untrusted/potentially hostile) can contain hundreds of thousands
of distinct `ModeInfo` entries (e.g., `{"id":"000001","name":""}` is 25 bytes, ~650k entries in 16 MiB). Running
`Vec::contains` on N distinct entries performs O(N^2) string comparisons (~2e11 comparisons for 650k entries) on the
tokio blocking pool before `validate()` would discard the oversized list anyway. (Also, if `modes` holds >512 entries
with <=512 unique IDs, deduplicating before `validate()` causes an over-limit `modes` list to pass `validate()` instead
of being rejected.)

Fix: Run the deduplication _after_ `DirectAgentOutput::SessionMetaUpdated(state.meta.clone()).validate()` succeeds (so
`modes.len() <= DIRECT_AGENT_MAX_LIST`), or use a `HashSet` (and still validate the original list length first).

How to verify: Construct a checkpoint with `state.meta.modes` containing 100,000 distinct `{ "id": "m{i}", "name": "" }`
entries (~2.5 MiB) and call `AcpDriver::restore`: it performs ~5 billion comparisons in `seen.contains` before reaching
line 1257 where `validate()` resets `state.meta` to default.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-runtime-hardening/f4` (finding), group `direct-agent-runtime-hardening`, findings log line 6
