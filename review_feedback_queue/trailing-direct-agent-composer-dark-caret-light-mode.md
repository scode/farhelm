# Direct-agent prompt editor caret stays dark on dark background in Light appearance

Reviewed commit: 742fa27886742f1dc9940d636fc645e45f3ad00a

## TLDR

When Farhelm is in Light appearance, the text cursor (caret) in a directly integrated agent's prompt editor is nearly
invisible—dark navy (`#1b2130`) on the dark charcoal (`#282c34`) terminal background—making editing or cursor
positioning in a prompt difficult.

## Details

Bucket: `high` (material UX degradation for every direct-agent session in Light appearance; no security or data-loss
impact).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Field::Composer` inherits Light `cx.theme().caret` on the permanently dark direct-agent surface

Reviewer record `direct-agent-turn-layout/f1` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:6206`.

- Reviewed commit: `742fa27886742f1dc9940d636fc645e45f3ad00a`
- Suggested bucket: `high`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: `Field::Composer` predated `742fa278`, so this is an incomplete dark-surface gap left behind by `#5893`'s
  Light-appearance pass. `R-F2Q8S` forbids forking GPUI Kit, so check `gpui-component` 0.9.1's public API for the
  cleanest non-forking override.

`DirectAgentView::render` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:7425`) always paints the direct-agent
surface on `theme::TERMINAL.background` (`#282c34`, `crates/gui/farhelm-gui/src/theme.rs:477`), even in Light
appearance. Commit `742fa278` added dark-surface overrides (`Button::on_dark(true)`, `ScrollBox::on_dark(true)`, dark
focus rings, dark colors in `InFlowStrip` and `voice::overlay::draw`) and modified `DirectAgentView::composer`
(`view.rs:6235`).

However, the composer's `TextInput::new(COMPOSER_ID, ...)` (`view.rs:6206`, rendered by `Field::Composer(area)` in
`crates/gui/farhelm-gui/src/components/text_input.rs:1495-1515`) wraps GPUI Kit's
`Textarea::new(&area).appearance(false)` without overriding the editor caret color. While typed text inherits
`.text_color(tone_color(Tone::Prompt))`, `gpui-component-0.9.1/src/input/input.rs:562-570` sets `InputEditorStyle.caret`
unconditionally from `cx.theme().caret`, which `kit_config(&LIGHT)` (`crates/gui/farhelm-gui/src/theme.rs:785,373`) maps
to `LIGHT.fg_0` (`#1b2130`). `#1b2130` over `#282c34` has ~1.15:1 contrast. The golden scenes in
`crates/gui/farhelm-gui/src/goldens/direct_agent.rs` do not focus the composer, so Light-mode goldens do not catch the
caret.

How to verify: Open a direct-agent session in Light appearance, focus the prompt editor, and observe the `#1b2130` caret
on `#282c34` (or inspect `InputEditorStyle::caret` in a Light-theme GPUI test).

Fix: Override the caret color for `Field::Composer` to a light terminal token (such as `theme::TERMINAL.cursor` or
`theme::DARK.fg_0`) using GPUI Kit's public styling API without forking Kit (`R-F2Q8S`), and cover focused-composer
Light appearance in a test or golden.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-turn-layout/f1` (finding), group `direct-agent-turn-layout`, findings log line 14
