# Folded zero-output commands cap bare exit unknown at 45% width instead of 60%

Reviewed commit: 9f978bbfb55c8e6f4f5c937f76f86ba6015912e6

## TLDR

In a narrow direct-agent pane (especially when terminal text size is zoomed up, or for a 100h+ command at the default
text size), a completed command that printed no output truncates its `exit unknown` label (`…xit unknown`) even though a
command with output beside it receives extra room and keeps `… exit unknown` readable.

## Details

Bucket: `other` (narrow-pane truncation discrepancy on zero-output folded command rows; no security, data-loss, or
blocking UX impact).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::folded_title` gates the 60% status floor on `rsplit_once(" · ")`

Reviewer record `direct-agent-transcript-and-header/l1` (finding, closed from lead at log line 2); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:5584-5591` (commit `9f978bbfb55c8e6f4f5c937f76f86ba6015912e6`; lines
`5687-5697` at tip `f7c380967876199507cee652fc7ab56e9749c3ba`).

- Reviewed commit: `9f978bbfb55c8e6f4f5c937f76f86ba6015912e6` (still present at
  `f7c380967876199507cee652fc7ab56e9749c3ba`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) requires `exit unknown` and the
  duration to stay readable down to a 720x560 window at the default text size; at default 14 pt it holds up to
  `99:59:59` (`10:05:22` leaves 97 px >= 93.6 px) and breaks at `100:00:00`+ (93 px < 93.6 px) or at >=16 pt terminal
  zoom with even a 1-minute duration.
- Caveats: Source and pixel-width math analysis only; not executed in tests.

In `crates/gui/farhelm-gui/src/direct_agent/view.rs:5687-5697` (at `f7c380967876199507cee652fc7ab56e9749c3ba`,
`view.rs:5584-5591` at `9f978bbfb55c`), `DirectAgentView::folded_title` computes the widened status reservation (up to
60% of canvas width) with:

```rust
let status = stat
    .as_ref()
    .and_then(|(text, _)| text.rsplit_once(" · "))
    .map_or(px(0.), |(_, status)| measure(format!("… {status}")));
...
let width = wanted.min(share(0.45).max(status.min(share(0.6))));
```

When a completed command produces no output (`tool_stat` in `transcript.rs:1859-1875`), its stat string is bare
`"exit unknown"` with no `" · "` separator. `rsplit_once(" · ")` returns `None`, so `status` evaluates to `px(0.)` and
the stat is capped at `share(0.45)` instead of `share(0.6)`.

With JetBrains Mono Nerd Font (advance 0.600) in a 320 px pane (`PANE_PADDING = 8` on each side, 2-cell gutter, 1-cell
clock gap):

- At 16 pt zoom (`secondary = 15 pt`, advance 9.0 px, main char 9.6 px) with a 1-minute duration (`1:05`),
  `bounds.size.width` is `304 - 19.2 - (36 + 9.6) = 239.2 px`, so `share(0.45) = 107 px < 108 px` (`"exit unknown"`),
  truncating it to `…xit unknown` while `"1 line · exit unknown"` gets `126 px` within `share(0.6) = 143 px` and stays
  readable.
- At default 14 pt (`secondary = 13 pt`, advance 7.8 px), the same truncation hits at 3-digit hour durations
  (`100:05:22`, `bounds = 208.6 px`, `share(0.45) = 93 px < 93.6 px`).

How to verify: Render a folded zero-output command with a 1-minute duration in a 320 px pane at 16 pt terminal text size
(or a 100h+ duration at 14 pt) and compare its stat truncation against an adjacent command with
`"1 line · exit unknown"`.

Fix: Pass whether the stat carries a status (or measure the bare status string when `stat` has no `" · "` and represents
a command/call status rather than a pure line/diff count) so bare `"exit unknown"` receives the same `share(0.6)` floor
as `"… exit unknown"`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-transcript-and-header/l1` (finding, closed from lead), group `direct-agent-transcript-and-header`,
  findings log line 2
