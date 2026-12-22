# Direct-agent proto contract manifest omits R-MC1DX for its 10-minute recording cap

Reviewed commit: a4a4da10de1fa73373c31501becec2f666fcfede

## TLDR

Changing the ten-minute voice recording limit in the product specification (`CONTRACT/voice-dictation.md`, `R-MC1DX`)
would not automatically route the direct-agent wire protocol contract
(`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), even though the wire protocol hard-codes and enforces that exact
600,000 ms ceiling and rejects longer recordings.

## Details

Bucket: `other` (spec-manifest routing gap only; no runtime bug today because `DIRECT_AGENT_MAX_RECORDING_MS` matches
`R-MC1DX`'s ten-minute cap).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `crates/farhelm-proto/src/direct_agent/CONTRACT.md` omits `implements_rules = ["R-MC1DX"]`

Reviewer record `voice-origin-protocol/f1` (finding, log line 4); location:
`crates/farhelm-proto/src/direct_agent/CONTRACT.md:1-6` and `crates/farhelm-proto/src/direct_agent.rs:64,1037-1039`.

- Reviewed commit: `a4a4da10de1fa73373c31501becec2f666fcfede`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Spec-routing soundness gap only.

`crates/farhelm-proto/src/direct_agent.rs:64` defines `pub const DIRECT_AGENT_MAX_RECORDING_MS: u64 = 600_000;`, and
`validate_recordings` (`direct_agent.rs:1037-1039`) rejects any `PromptRecording` with
`duration_ms > DIRECT_AGENT_MAX_RECORDING_MS` (`"recording exceeds ten minutes"`). `R-Q6JN1` in
`crates/farhelm-proto/src/direct_agent/CONTRACT.md:257-269` documents
`"The length is in milliseconds, at most 600,000."`

That ten-minute cap directly enforces `CONTRACT/voice-dictation.md` `R-MC1DX`
(`"At ten minutes of audio stop and send what was recorded"`). Under `.agents/spec-compliance-review.md` ("Manifest
honesty"), a module that can break a specific rule of a product part it does not otherwise own must pin it in
`implements_rules`. `scripts/spec-for --part voice-dictation` confirms
`crates/farhelm-proto/src/direct_agent/CONTRACT.md` is not routed (its front matter at lines 1-4 lists `implements`
without `voice-dictation` and no `implements_rules`).

Fix: Add `implements_rules = ["R-MC1DX"]` to `crates/farhelm-proto/src/direct_agent/CONTRACT.md`'s front matter and run
`python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-origin-protocol/f1` (finding), group `voice-origin-protocol`, findings log line 4
