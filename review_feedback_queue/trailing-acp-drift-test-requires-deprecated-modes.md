# Real-agent ACP drift test still requires deprecated session/new modes.availableModes

Reviewed commit: 171c1d10761252263a8a5484a87537bc1382f8c1

## TLDR

The real-agent ACP drift test still requires Antigravity (`agy acp`) to return the deprecated `modes.availableModes`
field in `session/new` instead of checking for the `mode` entry in `configOptions`, so the drift suite will falsely fail
if Antigravity removes the deprecated `modes` field.

## Details

Bucket: `other` (maintainer drift test tooling; no product runtime impact).

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Wire::record` in `drift/acp_base.rs` still checks `result["modes"]["availableModes"]`

Reviewer record `antigravity-acp-mode-config/f2` (finding, log line 7); location:
`crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:119`.

- Reviewed commit: `171c1d10761252263a8a5484a87537bc1382f8c1`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

Commit `171c1d10761252263a8a5484a87537bc1382f8c1` migrated Antigravity (ACP) permission modes off deprecated `modes` /
`current_mode_update` onto the `configOptions` entry with ID `mode`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-3CZP5`: "read permission modes only from the
`configOptions` entry with ID `mode` ... Ignore deprecated `modes` and `current_mode_update` silently").

However, `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:119-125` (checked at `acp_base.rs:165-169`) was
not updated and still requires:

```rust
menus: result["modes"]["availableModes"]
    .as_array()
    .is_some_and(|a| !a.is_empty())
    && result["configOptions"]
        .as_array()
        .is_some_and(|a| !a.is_empty()),
```

If `agy acp` drops the deprecated `modes` field from `session/new`, `drift_antigravity_acp` will fail with
`"session/new lacks available modes or config options"` even though Farhelm no longer reads `modes`.

How to verify: Inspect `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs:119-125,165-169` against
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-3CZP5`.

Fix: Update `Wire::record` in `crates/farhelm/tests/e2e/real_agent_capture/drift/acp_base.rs` to verify that
`result["configOptions"]` is a non-empty array containing an entry with `id == "mode"` and non-empty `options`, and
update the error message at line 167 accordingly.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `antigravity-acp-mode-config/f2` (finding), group `antigravity-acp-mode-config`, findings log line 7
