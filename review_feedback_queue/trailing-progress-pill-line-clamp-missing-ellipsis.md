# ProgressPill step message uses line_clamp(2) without text_ellipsis()

Reviewed commit: 3b63ec73db6a62f984cccbe9f12f7fa22757e885

## TLDR

When a sandbox preparation or environment launch step emits a status message longer than two lines, the launch progress
pill hard-clips the second line at the right edge instead of ending it with an ellipsis as intended.

## Details

Bucket: `other` (visual clipping polish on multi-line launch progress messages; full text remains in the accessible
name).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `Report::draw` omits `.text_ellipsis()` after `.line_clamp(MESSAGE_LINES)`

Reviewer record `launcher-recipe-build/f2` (finding, log line 17); location:
`crates/gui/farhelm-gui/src/launcher/pill.rs:70-71,256` (commit `3b63ec73db6a62f984cccbe9f12f7fa22757e885`, still
present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `3b63ec73db6a62f984cccbe9f12f7fa22757e885` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis of vendored GPUI text layout only; not executed in tests.

At `crates/gui/farhelm-gui/src/launcher/pill.rs:70-71`, `MESSAGE_LINES` is documented as: "How many lines of a step's
message show before it ends in an ellipsis. Its accessible name has all of it." At `pill.rs:256`, however,
`Report::draw` renders:

```rust
.child(host_text::element(now).line_clamp(MESSAGE_LINES))
```

without chaining `.text_ellipsis()`. In `crates/gui/farhelm-gui/src/host_text.rs:258-260`, `host_text::element` returns
a plain `div().child(text.presentation())` with `text_overflow: None`. In vendored GPUI
(`vendor/gpui-pre/src/styled.rs:145-149`), `Styled::line_clamp` sets only `text_style.line_clamp = Some(lines)` and
`self.overflow_hidden()` without setting `text_style.text_overflow`. In `vendor/gpui-pre/src/elements/text.rs:731-781`,
`line_wrapper.truncate_wrapped_line(...)` (which appends `ELLIPSIS`) runs only when `text_style.text_overflow` is
`Some(...)`. With `text_overflow == None`, `LineLayout::wrap_boundaries`
(`vendor/gpui-pre/src/text_system/line_layout.rs:272-277`) stops wrapping after line 1 and leaves the remainder
overflowing line 2 where `overflow_hidden()` hard-clips it (potentially mid-word or mid-glyph) without an ellipsis.
Compare `crates/gui/farhelm-gui/src/direct_agent/view.rs:7204,7212-7213`, which chains `.line_clamp(2).text_ellipsis()`.
The real-font pill test (`crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs:1203-1244`) uses a one-line step
message and does not exercise 2-line clamping.

How to verify: Render `ProgressPill` with a step message that wraps past 2 lines in `sandbox_view_tests.rs` and inspect
the shaped line / `text_overflow` style.

Fix: Chain `.text_ellipsis()` at `crates/gui/farhelm-gui/src/launcher/pill.rs:256`
(`host_text::element(now).line_clamp(MESSAGE_LINES).text_ellipsis()`) and cover a >2-line step message in
`sandbox_view_tests.rs`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/f2` (finding), group `launcher-recipe-build`, findings log line 17
