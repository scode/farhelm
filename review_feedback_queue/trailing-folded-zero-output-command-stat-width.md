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

### Additional affected callers and title-link impact from `ee83080a` review (`direct-agent-folding-and-header/l2`)

Auditing every caller of `folded_title`, `tool_stat`, and `Row::stat` at `ee83080ac531a020e31579c8274936a4ec8ba21a`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:5683-5699,5820,7075` and `transcript.rs:1818-1855`) shows the same
`rsplit_once(" · ")` fallback to `share(0.45)` also affects three additional status-only callers, and whenever
`width < wanted`, `view.rs:5695-5699` drops `TextProbe`, disabling every link in the row's title even when the title
itself fits:

- **Default-folded output-less cancelled `Read`/`Search`/`Fetch`/`Think` calls (`"cancelled"`, 9 chars)** and manually
  folded output-less cancelled calls of any `ToolKind`: truncate at 320 px from 19 pt + `1:05:22` (`87 px < 97.2 px`),
  20 pt + `1:05` (`100 px < 102.6 px`), and 25 pt with no duration (`123 px < 129.6 px`), whereas `"1 line · cancelled"`
  gets `share(0.6)` and stays whole.
- **Manually folded output-less `running` (7 chars) or `failed` (6 chars) calls** of any `ToolKind`: truncate at 320 px
  at high zoom (`running`: 23 pt + `1:05:22` or 25 pt + `1:05`; `failed`: 25 pt + `1:05:22` or 28 pt + `1:05`), while
  output-bearing equivalents get `share(0.6)`.
- **`DirectAgentView::waiting_prompt` (`view.rs:7075`) lone-recording in-flight prompts (`"sending…"`, 8 chars)**: at
  320 px and 27–28 pt (`TextSize::MAX`), `share(0.45) = 121–122 px < wanted = 124.8–129.6 px`, truncating `"sending…"`
  even though `share(0.6) = 162 px` fits it whole and `waiting_prompt` states
  `// Reserve the status before cutting the title.` (`view.rs:7064`). (`"queued"` fits in `share(0.45)` through 28 pt;
  count-only stats on `Item::Thought` and completed non-`Execute` tools are intentionally 45%-capped.)

When fixing `folded_title`, pass an explicit status indicator (for example `FoldedStat { text, status: Option<&str> }`)
from both `tool_stat`/`Row` and `waiting_prompt`, measuring `wanted` directly for the `share(0.6)` floor on status-only
stats (without a leading `"… "` prefix), and cover output-less `exit unknown`, output-less `cancelled` read/search, and
zoomed `waiting_prompt` `"sending…"` in narrow-pane tests.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-transcript-and-header/l1` (finding, closed from lead), group `direct-agent-transcript-and-header`,
  findings log line 2

Extended by trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a`
(run `029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `direct-agent-folding-and-header/l2` (finding, revised in Turn 2 synthesis), group `direct-agent-folding-and-header`,
  findings log line 13
